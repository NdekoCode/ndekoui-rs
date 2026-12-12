use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, HtmlTextAreaElement};
use ndekoui_leptos::icons::{CheckIcon, CircleAlertIcon, LoaderIcon, MicIcon};
use ndekoui_leptos::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};
use ndekoui_leptos::time::{now_ms, wait_ms};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_agent_run::{ClockGateContext, use_now};
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hidden_if, hold, pressed_quiet_of, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::lib::media_clock::format_clock;
use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_loader::{LoaderSize, TextLoader};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::level_bars::LevelBars;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::textarea::Textarea;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Phase {
    Idle,
    Recording,
    Transcribing,
    Writing,
    Failed,
}

/// The controls a demonstration shows held down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PressKey {
    Key,
    Cancel,
}

/// Where the words go, in UTF-16 units as the field counts them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct CaretRange {
    start: usize,
    end: usize,
}

const MIN_TAKE_MS: f64 = 1000.0;

const WORD_GAP_MS: u64 = 75;

const BAR_COUNT: u32 = 24;

const MAX_FIELD_HEIGHT: i32 = 220;

const SHORT_FAILURE: &str = "That was under a second. Record a little longer";

const FIELD_LABEL: &str = "Meeting notes";

const PLACEHOLDER: &str = "Type or dictate your notes";

const RECORDING_ANNOUNCEMENT: &str =
    "Recording. Press the key again or Space to stop, Escape to cancel";

const FIELD: &str = "bg-card hairline-ring ring-foreground/12 dark:ring-foreground/15 has-[textarea:focus]:ring-ring/25 @container flex flex-col rounded-xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-shadow duration-150 has-[textarea:focus]:ring-[3px]";

const TEXTAREA: &str = "max-h-none min-h-14 border-0 bg-transparent px-2 py-1.5 shadow-none ring-0 focus-visible:ring-0 dark:bg-transparent";

const SHORT_TAKE_MS: f64 = 3500.0;

const SHORT_PHRASE: &str = "Move the launch review to Thursday at ten";

const LONG_PHRASE: &str = "Move the launch review to Thursday at ten and ask Priya to bring the rollout numbers for the three pilot teams";

const TRANSCRIBE_MS: u64 = 1100;

const START_TEXT: &str = "Notes for Monday: ask Priya for the rollout numbers. ";

/// How long the demonstration speaks before it stops the take: short
/// enough for the short sentence.
const TAKE_MS: f64 = 2600.0;

/// One take in three is dropped with Escape, so the strip shows how it
/// folds back.
const CANCEL_ROUND: u32 = 3;

fn key_name_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Recording => "done",
        Phase::Transcribing | Phase::Writing => "busy",
        _ => "mic",
    }
}

fn key_label_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Recording => "Stop and transcribe",
        Phase::Transcribing | Phase::Writing => "Transcribing",
        _ => "Start dictation",
    }
}

fn key_glyph_of(phase: Phase) -> AnyView {
    match phase {
        Phase::Recording => view! { <CheckIcon /> }.into_any(),
        Phase::Transcribing | Phase::Writing => {
            view! { <LoaderIcon class="animate-spin" /> }.into_any()
        }
        _ => view! { <MicIcon /> }.into_any(),
    }
}

fn is_busy_phase(phase: Phase) -> bool {
    let is_transcribing = phase == Phase::Transcribing;
    let is_writing = phase == Phase::Writing;
    is_transcribing || is_writing
}

fn needs_space_between(before: &str, after: &str) -> bool {
    if before.is_empty() {
        return false;
    }
    if after.is_empty() {
        return false;
    }
    let ends_with_space = before.chars().last().is_some_and(char::is_whitespace);
    let starts_with_space = after.chars().next().is_some_and(char::is_whitespace);
    !ends_with_space && !starts_with_space
}

fn space_if(is_needed: bool) -> &'static str {
    if is_needed {
        return " ";
    }
    ""
}

fn trailing_if(is_last: bool, trailing: &'static str) -> &'static str {
    if is_last {
        return trailing;
    }
    ""
}

fn words_in(text: &str) -> Vec<&str> {
    text.split_whitespace().collect()
}

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// The byte where `offset` UTF-16 units of `text` end.
fn byte_index_of(text: &str, offset: usize) -> usize {
    let mut units = 0;
    for (index, character) in text.char_indices() {
        if units >= offset {
            return index;
        }
        units += character.len_utf16();
    }
    text.len()
}

fn announcement_of(phase: Phase, added: String) -> String {
    match phase {
        Phase::Recording => RECORDING_ANNOUNCEMENT.to_string(),
        Phase::Transcribing => "Transcribing".to_string(),
        Phase::Failed => SHORT_FAILURE.to_string(),
        _ => added,
    }
}

/// While it transcribes, the key keeps its colour: it is working, not
/// unavailable.
fn busy_class_of(is_busy: bool) -> &'static str {
    if is_busy {
        return "data-disabled:opacity-100 disabled:opacity-100";
    }
    ""
}

fn blink_class_of(is_blinking: bool) -> &'static str {
    if is_blinking {
        return "animate-pulse";
    }
    ""
}

/// `aria-hidden` as React writes it: `"true"`, or no attribute.
fn hidden_text_of(is_demonstrated: bool) -> Option<String> {
    let is_hidden = hidden_if(is_demonstrated);
    is_hidden.map(|hidden| hidden.to_string())
}

/// A longer take gives a longer sentence, the way a real speech service
/// would.
async fn demo_transcribe(take_ms: f64) -> &'static str {
    wait_ms(TRANSCRIBE_MS).await;
    let is_short = take_ms < SHORT_TAKE_MS;
    if is_short {
        return SHORT_PHRASE;
    }
    LONG_PHRASE
}

fn writing_ms_of(phrase: &str) -> f64 {
    let words = words_in(phrase);
    let steps = words.len() as f64 + 1.0;
    steps * WORD_GAP_MS as f64
}

/// What the microphone key and Escape do, for a demonstration beside the
/// field, as React's `DictationHandle`.
#[derive(Clone, Copy)]
struct DictationHandle {
    press: Callback<PressKey>,
    press_key: Callback<()>,
    cancel: Callback<()>,
}

/// The dictation field's state and what changes it.
#[derive(Clone, Copy)]
struct Dictation {
    notes: RwSignal<String>,
    phase: RwSignal<Phase>,
    recording_since: RwSignal<f64>,
    added: RwSignal<String>,
    timeouts: Timeouts,
    root: NodeRef<Div>,
    selection: StoredValue<Option<CaretRange>>,
    insert_at: StoredValue<CaretRange>,
    request: StoredValue<u64>,
    is_demonstrated: Signal<bool>,
}

impl Dictation {
    fn textarea(&self) -> Option<HtmlTextAreaElement> {
        let root = self.root.get_untracked()?;
        let found = root.query_selector("textarea").ok().flatten()?;
        found.dyn_into::<HtmlTextAreaElement>().ok()
    }

    fn focus_key(&self) {
        let Some(root) = self.root.get_untracked() else {
            return;
        };
        let found = root.query_selector("button[aria-label]").ok().flatten();
        let Some(found) = found else {
            return;
        };
        let Ok(key) = found.dyn_into::<HtmlElement>() else {
            return;
        };
        let _ = key.focus();
    }

    fn can_move_focus(&self) -> bool {
        let is_demonstrated = self.is_demonstrated.get_untracked();
        !is_demonstrated
    }

    fn remember_selection(&self) {
        let Some(textarea) = self.textarea() else {
            return;
        };
        let start = textarea.selection_start().ok().flatten().unwrap_or(0);
        let end = textarea.selection_end().ok().flatten().unwrap_or(0);
        let range = CaretRange {
            start: start as usize,
            end: end as usize,
        };
        self.selection.set_value(Some(range));
    }

    fn caret_range(&self) -> CaretRange {
        let saved = self.selection.get_value();
        if let Some(saved) = saved {
            return saved;
        }
        let end = self.notes.with_untracked(|notes| utf16_len(notes));
        CaretRange { start: end, end }
    }

    /// Drops the transcription under way, if any.
    fn abort(&self) {
        self.request.try_update_value(|request| *request += 1);
    }

    fn start_recording(&self) {
        self.timeouts.clear_all();
        self.abort();
        self.insert_at.set_value(self.caret_range());
        self.added.set(String::new());
        self.recording_since.set(now_ms());
        self.phase.set(Phase::Recording);
    }

    fn cancel(&self) {
        self.timeouts.clear_all();
        self.abort();
        self.phase.set(Phase::Idle);
        self.added.set("Dictation cancelled".to_string());
        if self.can_move_focus() {
            self.focus_key();
        }
    }

    fn finish_writing(&self, written: String, caret: usize) {
        self.phase.set(Phase::Idle);
        self.added.set(format!("Added: {written}"));
        let range = CaretRange {
            start: caret,
            end: caret,
        };
        self.selection.set_value(Some(range));
        if !self.can_move_focus() {
            return;
        }
        let Some(textarea) = self.textarea() else {
            return;
        };
        let _ = textarea.focus();
        let place = caret as u32;
        let _ = textarea.set_selection_range(place, place);
    }

    fn write_words(&self, text: &str) {
        let range = self.insert_at.get_value();
        let value = self.notes.get_untracked();
        let start = byte_index_of(&value, range.start);
        let end = byte_index_of(&value, range.end);
        let before = value[..start].to_string();
        let after = value[end..].to_string();
        let leading = space_if(needs_space_between(&before, text));
        let trailing = space_if(needs_space_between(text, &after));
        let words = words_in(text);
        let written = text.trim().to_string();
        self.phase.set(Phase::Writing);
        for count in 1..=words.len() {
            let is_last = count == words.len();
            let shown = words[..count].join(" ");
            let tail = trailing_if(is_last, trailing);
            let next = format!("{before}{leading}{shown}{tail}{after}");
            let delay = count as u64 * WORD_GAP_MS;
            let notes = self.notes;
            self.timeouts.schedule(move || notes.set(next), delay);
        }
        let caret = utf16_len(&before) + utf16_len(leading) + utf16_len(&written);
        let steps = words.len() as u64 + 1;
        let done_at = steps * WORD_GAP_MS;
        let dictation = *self;
        self.timeouts
            .schedule(move || dictation.finish_writing(written, caret), done_at);
    }

    fn run_transcription(&self, take_ms: f64) {
        self.abort();
        let token = self.request.get_value();
        self.phase.set(Phase::Transcribing);
        let dictation = *self;
        spawn_local(async move {
            let text = demo_transcribe(take_ms).await;
            let is_current = dictation.request.try_get_value() == Some(token);
            if !is_current {
                return;
            }
            dictation.write_words(text);
        });
    }

    fn finish_recording(&self) {
        let since = self.recording_since.get_untracked();
        let duration_ms = now_ms() - since;
        let is_too_short = duration_ms < MIN_TAKE_MS;
        if is_too_short {
            self.phase.set(Phase::Failed);
            return;
        }
        self.run_transcription(duration_ms);
    }

    fn dismiss(&self) {
        self.phase.set(Phase::Idle);
        self.focus_key();
    }

    fn press_key(&self) {
        let phase = self.phase.get_untracked();
        if phase == Phase::Recording {
            self.finish_recording();
            return;
        }
        if is_busy_phase(phase) {
            return;
        }
        self.start_recording();
    }

    /// Fits the field to its text, up to `MAX_FIELD_HEIGHT`.
    fn fit_height(&self) {
        let Some(textarea) = self.textarea() else {
            return;
        };
        let style = HtmlElement::style(&textarea);
        let _ = style.set_property("height", "auto");
        let height = textarea.scroll_height().min(MAX_FIELD_HEIGHT);
        let _ = style.set_property("height", &format!("{height}px"));
    }
}

/// What a row of the strip under the field reads.
#[derive(Clone, Copy)]
struct Strip {
    dictation: Dictation,
    pressed: Signal<Option<PressKey>>,
    is_on_screen: Signal<bool>,
}

#[component]
fn Elapsed(since: RwSignal<f64>) -> impl IntoView {
    let now = use_now(250, true);
    let text = move || {
        let elapsed = now.get() - since.get();
        format_clock(elapsed)
    };
    view! { <span class="text-muted-foreground w-9 shrink-0 text-end text-xs tabular-nums">{text}</span> }
}

#[component]
fn RecordingDot(#[prop(into)] is_blinking: Signal<bool>) -> impl IntoView {
    let classes = move || {
        let blink = blink_class_of(is_blinking.get());
        cn(&["bg-destructive size-2 shrink-0 rounded-full", blink])
    };
    view! { <span aria-hidden="true" class=classes></span> }
}

/// One state of the strip under the field: it rises in as the field
/// changes state, and the last one is pinned while it leaves.
#[component]
fn StripRow(
    phase: Phase,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    strip: Strip,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let style = move || presence.style();
    let dictation = strip.dictation;
    let cancel = move |_: ev::MouseEvent| dictation.cancel();
    match phase {
        Phase::Recording => {
            let cancel_classes = Signal::derive(move || {
                let is_pressed = strip.pressed.get() == Some(PressKey::Cancel);
                cn(&["text-muted-foreground gap-1.5", pressed_quiet_of(is_pressed)])
            });
            view! {
                <div class="flex min-w-0 flex-1 items-center gap-2.5" style=style node_ref=presence.node()>
                    <RecordingDot is_blinking=strip.is_on_screen />
                    <LevelBars
                        is_active=strip.is_on_screen
                        count=BAR_COUNT
                        seed=0.8
                        class="min-w-0 flex-1 justify-end overflow-hidden"
                    />
                    <Elapsed since=dictation.recording_since />
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=cancel
                        attr:aria-keyshortcuts="Escape"
                        class=cancel_classes
                    >
                        "Cancel"
                        <Kbd attr:aria-hidden="true" class="hidden @xs:inline-flex">
                            "Esc"
                        </Kbd>
                    </Button>
                </div>
            }
            .into_any()
        }
        Phase::Transcribing => {
            let hidden = move || hidden_text_of(dictation.is_demonstrated.get());
            view! {
                <div class="flex min-w-0 flex-1 items-center justify-between gap-2" style=style node_ref=presence.node()>
                    <span aria-hidden=hidden>
                        <TextLoader text="Transcribing" size=LoaderSize::Sm />
                    </span>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=cancel
                        class="text-muted-foreground"
                    >
                        "Cancel"
                    </Button>
                </div>
            }
            .into_any()
        }
        Phase::Writing => view! {
            <p class="text-muted-foreground flex-1 text-xs" style=style node_ref=presence.node()>
                "Adding the words at the caret"
            </p>
        }
        .into_any(),
        Phase::Failed => view! {
            <div class="flex min-w-0 flex-1 flex-wrap items-center gap-x-2 gap-y-1" style=style node_ref=presence.node()>
                <p class="text-destructive-ink flex min-w-0 flex-1 items-start gap-1.5 text-xs leading-5">
                    <CircleAlertIcon class="mt-0.5 size-3.5 shrink-0" />
                    {SHORT_FAILURE}
                </p>
                <span class="flex items-center gap-1">
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=move |_| dictation.dismiss()
                        class="text-muted-foreground"
                    >
                        "Dismiss"
                    </Button>
                </span>
            </div>
        }
        .into_any(),
        Phase::Idle => view! {
            <p class="text-muted-foreground flex-1 truncate text-xs" style=style node_ref=presence.node()>
                "Press the microphone, or Space on it, to dictate"
            </p>
        }
        .into_any(),
    }
}

/// A notes field that takes dictation: the microphone key records a take,
/// a strip under the text shows the level and the time, and the words land
/// at the caret one by one once transcribed. Escape drops the take.
#[component]
fn DictationField(
    notes: RwSignal<String>,
    handle: StoredValue<Option<DictationHandle>>,
    #[prop(into)] is_demonstrated: Signal<bool>,
) -> impl IntoView {
    let (pressed, press) = use_press::<PressKey>();
    let gate = use_context::<ClockGateContext>();
    let is_on_screen = match gate {
        Some(ClockGateContext(is_open)) => is_open,
        None => Signal::stored(true),
    };
    let dictation = Dictation {
        notes,
        phase: RwSignal::new(Phase::Idle),
        recording_since: RwSignal::new(0.0),
        added: RwSignal::new(String::new()),
        timeouts: use_timeouts(),
        root: NodeRef::new(),
        selection: StoredValue::new(None),
        insert_at: StoredValue::new(CaretRange::default()),
        request: StoredValue::new(0),
        is_demonstrated,
    };
    on_cleanup(move || dictation.abort());
    handle.set_value(Some(DictationHandle {
        press,
        press_key: Callback::new(move |()| dictation.press_key()),
        cancel: Callback::new(move |()| dictation.cancel()),
    }));
    let field_id = use_id();
    let phase = dictation.phase;
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    let strip_list = use_swap(phase, |current: &Phase| *current);
    let strip = Strip {
        dictation,
        pressed,
        is_on_screen,
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        notes.track();
        dictation.fit_height();
    });
    let is_locked = move || {
        let current = phase.get();
        let is_recording = current == Phase::Recording;
        let is_busy = is_busy_phase(current);
        is_recording || is_busy
    };
    let is_busy = Signal::derive(move || is_busy_phase(phase.get()));
    let key_label = move || key_label_of(phase.get());
    let key_name = Signal::derive(move || key_name_of(phase.get()).to_string());
    let key_glyph = move || key_glyph_of(phase.get());
    let key_classes = Signal::derive(move || {
        let busy = busy_class_of(is_busy.get());
        let is_pressed = pressed.get() == Some(PressKey::Key);
        cn(&[busy, pressed_solid_of(is_pressed)])
    });
    let handle_escape = move |event: ev::KeyboardEvent| {
        if event.key() != "Escape" {
            return;
        }
        let current = phase.get_untracked();
        let is_recording = current == Phase::Recording;
        let is_transcribing = current == Phase::Transcribing;
        let can_cancel = is_recording || is_transcribing;
        if !can_cancel {
            return;
        }
        event.prevent_default();
        dictation.cancel();
    };
    let message = Signal::derive(move || {
        let announcement = announcement_of(phase.get(), dictation.added.get());
        spoken_unless(is_demonstrated.get(), &announcement).to_string()
    });
    let rows = move || strip_list.rows();
    view! {
        <div class=FIELD node_ref=dictation.root on:keydown=handle_escape>
            <label for=field_id.clone() class="sr-only">
                {FIELD_LABEL}
            </label>
            <Textarea
                value=notes
                on_value_change=move |text: String| notes.set(text)
                on:select=move |_| dictation.remember_selection()
                on:keyup=move |_| dictation.remember_selection()
                on:mouseup=move |_| dictation.remember_selection()
                attr:id=field_id
                attr:rows=2
                attr:placeholder=PLACEHOLDER
                attr:readonly=is_locked
                class=TEXTAREA
            />
            <div class="flex min-h-8 items-center gap-2 ps-1.5">
                <div class="relative flex min-w-0 flex-1 items-center">
                    <For each=rows key=|row| row.key let:row>
                        <StripRow phase=row.key presence=row.presence motion=motion strip=strip />
                    </For>
                </div>
                <Button
                    size=ButtonSize::Icon
                    attr:aria-label=key_label
                    disabled=is_busy
                    focusable_when_disabled=true
                    on_click=move |_| dictation.press_key()
                    class=key_classes
                >
                    <AnimatedSize r#as=AnimatedSizeAs::Span axis=SizeAxis::Width>
                        <Swap swap_key=key_name>{key_glyph}</Swap>
                    </AnimatedSize>
                </Button>
            </div>
            <LiveRegion message=message />
        </div>
    }
}

fn act(handle: StoredValue<Option<DictationHandle>>, run: impl Fn(DictationHandle)) {
    let found = handle.try_get_value().flatten();
    if let Some(found) = found {
        run(found);
    }
}

fn press_step(
    after: f64,
    handle: StoredValue<Option<DictationHandle>>,
    key: PressKey,
) -> AutoplayStep {
    AutoplayStep::new(after, move || act(handle, |found| found.press.run(key)))
}

fn press_key_step(handle: StoredValue<Option<DictationHandle>>) -> AutoplayStep {
    let lead = PRESS_LEAD_MS as f64;
    AutoplayStep::new(lead, move || act(handle, |found| found.press_key.run(())))
}

fn cancel_step(handle: StoredValue<Option<DictationHandle>>) -> AutoplayStep {
    let lead = PRESS_LEAD_MS as f64;
    AutoplayStep::new(lead, move || act(handle, |found| found.cancel.run(())))
}

fn ending_of(
    is_cancel_round: bool,
    handle: StoredValue<Option<DictationHandle>>,
) -> Vec<AutoplayStep> {
    if is_cancel_round {
        return vec![
            press_step(1900.0, handle, PressKey::Cancel),
            cancel_step(handle),
            AutoplayStep::new(900.0, hold),
        ];
    }
    let writing_ms = writing_ms_of(SHORT_PHRASE);
    let settle_ms = TRANSCRIBE_MS as f64 + writing_ms + 900.0;
    vec![
        press_step(TAKE_MS, handle, PressKey::Key),
        press_key_step(handle),
        AutoplayStep::new(settle_ms, hold),
    ]
}

fn steps_of(round: u32, handle: StoredValue<Option<DictationHandle>>) -> Vec<AutoplayStep> {
    let is_cancel_round = round % CANCEL_ROUND == CANCEL_ROUND - 1;
    let mut steps = vec![
        press_step(1400.0, handle, PressKey::Key),
        press_key_step(handle),
    ];
    let ending = ending_of(is_cancel_round, handle);
    steps.extend(ending);
    steps
}

/// A meeting-notes field that takes dictation, shown by a demonstration
/// that records, transcribes and writes the words at the caret, and one
/// round in three drops the take with Escape.
#[component]
pub fn Voice03() -> impl IntoView {
    let notes = RwSignal::new(START_TEXT.to_string());
    let round = RwSignal::new(0_u32);
    let handle = StoredValue::new(None::<DictationHandle>);
    let steps = Signal::derive(move || steps_of(round.get(), handle));
    let reset_demo = move || {
        notes.set(START_TEXT.to_string());
        round.update(|current| *current += 1);
    };
    let options = AutoplayOptions::new()
        .loop_after(2600.0)
        .on_reset(reset_demo);
    let autoplay = use_autoplay::<Div>(steps, options);
    use_kept_height(autoplay.node_ref);
    view! {
        <div node_ref=autoplay.node_ref class="flex w-full max-w-[26rem] flex-col gap-2">
            <ClockGate is_active=autoplay.is_in_view>
                <p class="px-1 text-[13px] font-medium">"Meeting notes"</p>
                <DictationField notes=notes handle=handle is_demonstrated=autoplay.is_autoplaying />
                <p class="text-muted-foreground px-1 text-[11px]">
                    "Illustrative: the levels and the words are simulated, no microphone is used"
                </p>
            </ClockGate>
        </div>
    }
}

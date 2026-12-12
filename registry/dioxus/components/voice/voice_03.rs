use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, CircleAlertIcon, LoaderIcon, MicIcon};
use ndekoui_dioxus::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};
use ndekoui_dioxus::time::{now_ms, wait_ms};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    Recording,
    Transcribing,
    Writing,
    Failed,
}

impl std::fmt::Display for Phase {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = phase_name_of(*self);
        formatter.write_str(name)
    }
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

/// Where the script takes the id of the field's textarea.
const ID_SLOT: &str = "__ID__";

/// Runs the field's page work, since Dioxus desktop and mobile run Rust
/// outside the webview: it sends the textarea's selection each time it may
/// change, and takes `[kind, value]` messages: `fit` (the height to the
/// text, up to 220px), `key` (focus the microphone key), `caret` (focus the
/// text and put the caret at `value`) and `close`.
const FIELD_SCRIPT: &str = r#"
const textarea = document.getElementById("__ID__");
if (!textarea) {
  return;
}
const field = textarea.parentElement;
const EVENTS = ['select', 'keyup', 'mouseup'];
function remember() {
  dioxus.send([textarea.selectionStart, textarea.selectionEnd]);
}
for (const name of EVENTS) {
  textarea.addEventListener(name, remember);
}
while (true) {
  const [kind, value] = await dioxus.recv();
  if (kind === 'close') {
    for (const name of EVENTS) {
      textarea.removeEventListener(name, remember);
    }
    return;
  }
  if (kind === 'fit') {
    textarea.style.height = 'auto';
    const height = Math.min(textarea.scrollHeight, 220);
    textarea.style.height = `${height}px`;
  }
  if (kind === 'key') {
    field?.querySelector('button[aria-label]')?.focus();
  }
  if (kind === 'caret') {
    textarea.focus();
    textarea.setSelectionRange(value, value);
  }
}
"#;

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

fn key_glyph_of(phase: Phase) -> Element {
    match phase {
        Phase::Recording => rsx! {
            CheckIcon {}
        },
        Phase::Transcribing | Phase::Writing => rsx! {
            LoaderIcon { class: "animate-spin" }
        },
        _ => rsx! {
            MicIcon {}
        },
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

fn locked_attribute_of(is_locked: bool) -> Option<bool> {
    if is_locked {
        return Some(true);
    }
    None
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

async fn listen(mut selection: CopyValue<Option<CaretRange>>, mut script: Eval) {
    loop {
        let received = script.recv::<(usize, usize)>().await;
        match received {
            Ok((start, end)) => selection.set(Some(CaretRange { start, end })),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// The dictation field's state and what changes it.
#[derive(Clone, Copy)]
struct Dictation {
    notes: Signal<String>,
    phase: Signal<Phase>,
    recording_since: Signal<f64>,
    added: Signal<String>,
    timeouts: Timeouts,
    selection: CopyValue<Option<CaretRange>>,
    insert_at: CopyValue<CaretRange>,
    request: CopyValue<u64>,
    is_demonstrated: CopyValue<bool>,
    script: CopyValue<Option<Eval>>,
}

impl Dictation {
    fn send(&self, kind: &str, value: usize) {
        let script = *self.script.peek();
        let Some(script) = script else {
            return;
        };
        let _ = script.send((kind, value));
    }

    /// Starts the field's script once, for the textarea `field_id` names.
    fn start(&self, field_id: &str) {
        let is_running = self.script.peek().is_some();
        if is_running {
            return;
        }
        let source = FIELD_SCRIPT.replace(ID_SLOT, field_id);
        let script = document::eval(&source);
        let mut kept = self.script;
        kept.set(Some(script));
        spawn(listen(self.selection, script));
    }

    fn can_move_focus(&self) -> bool {
        let is_demonstrated = *self.is_demonstrated.peek();
        !is_demonstrated
    }

    fn caret_range(&self) -> CaretRange {
        let saved = *self.selection.peek();
        if let Some(saved) = saved {
            return saved;
        }
        let end = utf16_len(&self.notes.peek());
        CaretRange { start: end, end }
    }

    /// Drops the transcription under way, if any.
    fn abort(&self) {
        let mut request = self.request;
        let next = *request.peek() + 1;
        request.set(next);
    }

    fn start_recording(&self) {
        self.timeouts.clear_all();
        self.abort();
        let range = self.caret_range();
        let mut insert_at = self.insert_at;
        insert_at.set(range);
        let mut added = self.added;
        added.set(String::new());
        let mut recording_since = self.recording_since;
        recording_since.set(now_ms());
        let mut phase = self.phase;
        phase.set(Phase::Recording);
    }

    fn cancel(&self) {
        self.timeouts.clear_all();
        self.abort();
        let mut phase = self.phase;
        phase.set(Phase::Idle);
        let mut added = self.added;
        added.set("Dictation cancelled".to_string());
        if self.can_move_focus() {
            self.send("key", 0);
        }
    }

    fn finish_writing(&self, written: String, caret: usize) {
        let mut phase = self.phase;
        phase.set(Phase::Idle);
        let mut added = self.added;
        added.set(format!("Added: {written}"));
        let mut selection = self.selection;
        let range = CaretRange {
            start: caret,
            end: caret,
        };
        selection.set(Some(range));
        if !self.can_move_focus() {
            return;
        }
        self.send("caret", caret);
    }

    fn write_words(&self, text: &str) {
        let range = *self.insert_at.peek();
        let value = self.notes.peek().clone();
        let start = byte_index_of(&value, range.start);
        let end = byte_index_of(&value, range.end);
        let before = value[..start].to_string();
        let after = value[end..].to_string();
        let leading = space_if(needs_space_between(&before, text));
        let trailing = space_if(needs_space_between(text, &after));
        let words = words_in(text);
        let written = text.trim().to_string();
        let mut phase = self.phase;
        phase.set(Phase::Writing);
        for count in 1..=words.len() {
            let is_last = count == words.len();
            let shown = words[..count].join(" ");
            let tail = trailing_if(is_last, trailing);
            let next = format!("{before}{leading}{shown}{tail}{after}");
            let delay = count as u64 * WORD_GAP_MS;
            let mut notes = self.notes;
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
        let token = *self.request.peek();
        let mut phase = self.phase;
        phase.set(Phase::Transcribing);
        let dictation = *self;
        spawn(async move {
            let text = demo_transcribe(take_ms).await;
            let current = *dictation.request.peek();
            if current != token {
                return;
            }
            dictation.write_words(text);
        });
    }

    fn finish_recording(&self) {
        let since = *self.recording_since.peek();
        let duration_ms = now_ms() - since;
        let is_too_short = duration_ms < MIN_TAKE_MS;
        if is_too_short {
            let mut phase = self.phase;
            phase.set(Phase::Failed);
            return;
        }
        self.run_transcription(duration_ms);
    }

    fn dismiss(&self) {
        let mut phase = self.phase;
        phase.set(Phase::Idle);
        self.send("key", 0);
    }

    fn press_key(&self) {
        let phase = *self.phase.peek();
        if phase == Phase::Recording {
            self.finish_recording();
            return;
        }
        if is_busy_phase(phase) {
            return;
        }
        self.start_recording();
    }
}

#[component]
fn Elapsed(since: f64) -> Element {
    let now = use_now(250, true);
    let elapsed = now() - since;
    let text = format_clock(elapsed);
    rsx! {
        span { class: "text-muted-foreground w-9 shrink-0 text-end text-xs tabular-nums",
            "{text}"
        }
    }
}

#[component]
fn RecordingDot(is_blinking: bool) -> Element {
    let blink = blink_class_of(is_blinking);
    let classes = cn(&["bg-destructive size-2 shrink-0 rounded-full", blink]);
    rsx! {
        span { "aria-hidden": "true", class: classes }
    }
}

/// One state of the strip under the field: it rises in as the field
/// changes state, and the last one is pinned while it leaves.
#[component]
fn StripRow(
    phase: Phase,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_cancel_pressed: bool,
    is_on_screen: bool,
    recording_since: f64,
    is_demonstrated: bool,
    on_cancel: EventHandler<()>,
    on_dismiss: EventHandler<()>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let style = presence.style();
    match phase {
        Phase::Recording => {
            let cancel_classes = cn(&[
                "text-muted-foreground gap-1.5",
                pressed_quiet_of(is_cancel_pressed),
            ]);
            rsx! {
                div {
                    class: "flex min-w-0 flex-1 items-center gap-2.5",
                    style,
                    "data-ndekoui-pop": presence.pop_id(),
                    "data-ndekoui-presence": presence.mark(),
                    onmounted: move |event| presence.on_mounted(event),
                    RecordingDot { is_blinking: is_on_screen }
                    LevelBars {
                        is_active: is_on_screen,
                        count: BAR_COUNT,
                        seed: 0.8,
                        class: "min-w-0 flex-1 justify-end overflow-hidden",
                    }
                    Elapsed { since: recording_since }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_cancel.call(()),
                        aria_keyshortcuts: "Escape",
                        class: cancel_classes,
                        "Cancel"
                        Kbd {
                            aria_hidden: "true",
                            class: "hidden @xs:inline-flex",
                            "Esc"
                        }
                    }
                }
            }
        }
        Phase::Transcribing => rsx! {
            div {
                class: "flex min-w-0 flex-1 items-center justify-between gap-2",
                style,
                "data-ndekoui-pop": presence.pop_id(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                span { "aria-hidden": hidden_if(is_demonstrated),
                    TextLoader { text: "Transcribing", size: LoaderSize::Sm }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_cancel.call(()),
                    class: "text-muted-foreground",
                    "Cancel"
                }
            }
        },
        Phase::Writing => rsx! {
            p {
                class: "text-muted-foreground flex-1 text-xs",
                style,
                "data-ndekoui-pop": presence.pop_id(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                "Adding the words at the caret"
            }
        },
        Phase::Failed => rsx! {
            div {
                class: "flex min-w-0 flex-1 flex-wrap items-center gap-x-2 gap-y-1",
                style,
                "data-ndekoui-pop": presence.pop_id(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                p { class: "text-destructive-ink flex min-w-0 flex-1 items-start gap-1.5 text-xs leading-5",
                    CircleAlertIcon { class: "mt-0.5 size-3.5 shrink-0" }
                    "{SHORT_FAILURE}"
                }
                span { class: "flex items-center gap-1",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_dismiss.call(()),
                        class: "text-muted-foreground",
                        "Dismiss"
                    }
                }
            }
        },
        Phase::Idle => rsx! {
            p {
                class: "text-muted-foreground flex-1 truncate text-xs",
                style,
                "data-ndekoui-pop": presence.pop_id(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                "Press the microphone, or Space on it, to dictate"
            }
        },
    }
}

fn phase_key_of(phase: &Phase) -> Phase {
    *phase
}

fn phase_name_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Idle => "idle",
        Phase::Recording => "recording",
        Phase::Transcribing => "transcribing",
        Phase::Writing => "writing",
        Phase::Failed => "failed",
    }
}

/// A notes field that takes dictation: the microphone key records a take,
/// a strip under the text shows the level and the time, and the words land
/// at the caret one by one once transcribed. Escape drops the take.
#[component]
fn DictationField(
    notes: Signal<String>,
    handle: CopyValue<Option<DictationHandle>>,
    is_demonstrated: bool,
) -> Element {
    let (pressed, press) = use_press::<PressKey>();
    let gate = try_use_context::<ClockGateContext>();
    let is_on_screen = match gate {
        Some(ClockGateContext(is_open)) => is_open(),
        None => true,
    };
    let dictation = Dictation {
        notes,
        phase: use_signal(|| Phase::Idle),
        recording_since: use_signal(|| 0.0),
        added: use_signal(String::new),
        timeouts: use_timeouts(),
        selection: use_hook(|| CopyValue::new(None)),
        insert_at: use_hook(|| CopyValue::new(CaretRange::default())),
        request: use_hook(|| CopyValue::new(0)),
        is_demonstrated: use_hook(|| CopyValue::new(false)),
        script: use_hook(|| CopyValue::new(None::<Eval>)),
    };
    let mut demonstrated = dictation.is_demonstrated;
    demonstrated.set(is_demonstrated);
    use_hook(move || {
        let mut kept = handle;
        let actions = DictationHandle {
            press,
            press_key: Callback::new(move |()| dictation.press_key()),
            cancel: Callback::new(move |()| dictation.cancel()),
        };
        kept.set(Some(actions));
    });
    let field_id = use_id();
    let script_id = field_id.clone();
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let _ = notes.read();
        dictation.start(&script_id);
        dictation.send("fit", 0);
    });
    // The transcription under way stops with the component, as its task
    // does; the script lets go of the textarea.
    use_drop(move || dictation.send("close", 0));
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = rise_presence_of(should_reduce_motion());
    let phase = (dictation.phase)();
    let strip_list = use_swap(&phase, phase_key_of);
    let rows = strip_list.rows();
    let is_recording = phase == Phase::Recording;
    let is_busy = is_busy_phase(phase);
    let is_locked = is_recording || is_busy;
    let is_cancel_pressed = pressed() == Some(PressKey::Cancel);
    let is_key_pressed = pressed() == Some(PressKey::Key);
    let busy_class = busy_class_of(is_busy);
    let key_classes = cn(&[busy_class, pressed_solid_of(is_key_pressed)]);
    let recording_since = (dictation.recording_since)();
    let added = (dictation.added)();
    let announcement = announcement_of(phase, added);
    let message = spoken_unless(is_demonstrated, &announcement).to_string();
    let handle_escape = move |event: KeyboardEvent| {
        if event.key() != Key::Escape {
            return;
        }
        let current = *dictation.phase.peek();
        let is_recording = current == Phase::Recording;
        let is_transcribing = current == Phase::Transcribing;
        let can_cancel = is_recording || is_transcribing;
        if !can_cancel {
            return;
        }
        event.prevent_default();
        dictation.cancel();
    };
    let mut written_notes = notes;
    rsx! {
        div { class: FIELD, onkeydown: handle_escape,
            label { r#for: "{field_id}", class: "sr-only", "{FIELD_LABEL}" }
            Textarea {
                value: notes(),
                on_value_change: move |text: String| written_notes.set(text),
                id: "{field_id}",
                rows: "2",
                placeholder: PLACEHOLDER,
                readonly: locked_attribute_of(is_locked),
                class: TEXTAREA,
            }
            div { class: "flex min-h-8 items-center gap-2 ps-1.5",
                div { class: "relative flex min-w-0 flex-1 items-center",
                    for row in rows {
                        StripRow {
                            key: "{row.key}",
                            phase: row.key,
                            presence: row.presence,
                            motion,
                            is_cancel_pressed,
                            is_on_screen,
                            recording_since,
                            is_demonstrated,
                            on_cancel: move |()| dictation.cancel(),
                            on_dismiss: move |()| dictation.dismiss(),
                        }
                    }
                }
                Button {
                    size: ButtonSize::Icon,
                    aria_label: key_label_of(phase),
                    disabled: is_busy,
                    focusable_when_disabled: true,
                    onclick: move |_| dictation.press_key(),
                    class: key_classes,
                    AnimatedSize { r#as: AnimatedSizeAs::Span, axis: SizeAxis::Width,
                        Swap { swap_key: key_name_of(phase), {key_glyph_of(phase)} }
                    }
                }
            }
            LiveRegion { message }
        }
    }
}

fn act(handle: CopyValue<Option<DictationHandle>>, run: impl Fn(DictationHandle)) {
    let found = handle.try_peek().map(|kept| *kept);
    if let Ok(Some(found)) = found {
        run(found);
    }
}

fn press_step(
    after: f64,
    handle: CopyValue<Option<DictationHandle>>,
    key: PressKey,
) -> AutoplayStep {
    AutoplayStep::new(after, move || act(handle, |found| found.press.call(key)))
}

fn press_key_step(handle: CopyValue<Option<DictationHandle>>) -> AutoplayStep {
    let lead = PRESS_LEAD_MS as f64;
    AutoplayStep::new(lead, move || act(handle, |found| found.press_key.call(())))
}

fn cancel_step(handle: CopyValue<Option<DictationHandle>>) -> AutoplayStep {
    let lead = PRESS_LEAD_MS as f64;
    AutoplayStep::new(lead, move || act(handle, |found| found.cancel.call(())))
}

fn ending_of(
    is_cancel_round: bool,
    handle: CopyValue<Option<DictationHandle>>,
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

fn steps_of(round: u32, handle: CopyValue<Option<DictationHandle>>) -> Vec<AutoplayStep> {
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
pub fn Voice03() -> Element {
    let mut notes = use_signal(|| START_TEXT.to_string());
    let mut round = use_signal(|| 0_u32);
    let handle = use_hook(|| CopyValue::new(None::<DictationHandle>));
    let autoplay = use_autoplay(
        steps_of(round(), handle),
        AutoplayOptions::new().loop_after(2600.0).on_reset(move || {
            notes.set(START_TEXT.to_string());
            round += 1;
        }),
    );
    let kept = use_kept_height();
    rsx! {
        div {
            class: "flex w-full max-w-[26rem] flex-col gap-2",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            ClockGate { is_active: autoplay.is_in_view(),
                p { class: "px-1 text-[13px] font-medium", "Meeting notes" }
                DictationField {
                    notes,
                    handle,
                    is_demonstrated: autoplay.is_autoplaying(),
                }
                p { class: "text-muted-foreground px-1 text-[11px]",
                    "Illustrative: the levels and the words are simulated, no microphone is used"
                }
            }
        }
    }
}

use gpui::KeyDownEvent;
use ndekoui_gpui::control::{self, prevent_default};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{CheckIcon, CircleAlertIcon, LoaderIcon, MicIcon};
use ndekoui_gpui::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::{now_ms, wait_ms};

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PressKey {
    Key,
    Cancel,
}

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

fn field_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .container()
        .flex()
        .flex_col()
        .rounded(theme().radius_xl)
        .p_1p5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::SHADOW, 150, Curve::Default)
        .focus_within(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| look.ring_color(theme().foreground.opacity(0.15)))
}

fn textarea_look() -> Look {
    Look::new()
        .max_h(px(MOST_HEIGHT))
        .min_h(rems(3.5))
        .border_0()
        .bg(transparent_black())
        .px_2()
        .py_1p5()
        .shadow_none()
        .ring_width(px(0.0))
        .focus_visible(|look| look.ring_width(px(0.0)))
        .dark(|look| look.bg(transparent_black()))
}

const MOST_HEIGHT: f32 = 220.0;

const SHORT_TAKE_MS: f64 = 3500.0;

const SHORT_PHRASE: &str = "Move the launch review to Thursday at ten";

const LONG_PHRASE: &str = "Move the launch review to Thursday at ten and ask Priya to bring the rollout numbers for the three pilot teams";

const TRANSCRIBE_MS: u64 = 1100;

const START_TEXT: &str = "Notes for Monday: ask Priya for the rollout numbers. ";

const TAKE_MS: f64 = 2600.0;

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

fn key_glyph_of(phase: Phase) -> AnyElement {
    match phase {
        Phase::Recording => CheckIcon::new().into_any_element(),
        Phase::Transcribing | Phase::Writing => LoaderIcon::new()
            .look(Look::new().animate(Animation::Spin))
            .into_any_element(),
        _ => MicIcon::new().into_any_element(),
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

fn length_of(text: &str) -> usize {
    text.chars().count()
}

fn byte_index_of(text: &str, offset: usize) -> usize {
    let mut indices = text.char_indices();
    let found = indices.nth(offset);
    found.map_or(text.len(), |(index, _)| index)
}

fn announcement_of(phase: Phase, added: String) -> String {
    match phase {
        Phase::Recording => RECORDING_ANNOUNCEMENT.to_string(),
        Phase::Transcribing => "Transcribing".to_string(),
        Phase::Failed => SHORT_FAILURE.to_string(),
        _ => added,
    }
}

fn busy_look_of(is_busy: bool) -> Look {
    if is_busy {
        return Look::new()
            .disabled(|look| look.opacity(1.0))
            .when_data("disabled", |look| look.opacity(1.0));
    }
    Look::new()
}

fn blink_look_of(is_blinking: bool) -> Look {
    if is_blinking {
        return Look::new().animate(Animation::Pulse);
    }
    Look::new()
}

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

#[derive(Clone)]
struct DictationHandle {
    press: Callback<PressKey>,
    press_key: Callback<()>,
    cancel: Callback<()>,
}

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
    field_id: CopyValue<String>,
    is_demonstrated: CopyValue<bool>,
}

fn key_name_in(field_id: &str) -> String {
    format!("{field_id}-key")
}

impl Dictation {
    /// Keeps where the caret is, as pressing the microphone takes the focus out of the field.
    fn remember_caret(&self) {
        let selection = self.selection;
        page::with_selection_id(&self.field_id.peek(), move |start, end| {
            selection.set(Some(CaretRange { start, end }));
        });
    }

    fn focus_key(&self) {
        let name = key_name_in(&self.field_id.peek());
        page::focus_id(&name);
    }

    fn place_caret(&self, caret: usize) {
        let field_id = self.field_id.peek();
        page::focus_id(&field_id);
        page::select_range_id(&field_id, caret, caret);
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
        let end = length_of(&self.notes.peek());
        CaretRange { start: end, end }
    }

    fn abort(&self) {
        let next = *self.request.peek() + 1;
        self.request.set(next);
    }

    fn start_recording(&self) {
        self.timeouts.clear_all();
        self.abort();
        let range = self.caret_range();
        self.insert_at.set(range);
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
        self.selection.set(Some(range));
        if !self.can_move_focus() {
            return;
        }
        self.place_caret(caret);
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
        let caret = length_of(&before) + length_of(leading) + length_of(&written);
        let steps = words.len() as u64 + 1;
        let done_at = steps * WORD_GAP_MS;
        let dictation = *self;
        self.timeouts
            .schedule(move || dictation.finish_writing(written, caret), done_at);
    }

    fn run_transcription(&self, take_ms: f64) {
        self.abort();
        let token = *self.request.peek();
        self.phase.set(Phase::Transcribing);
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

struct Elapsed {
    key: Key,
    since: f64,
}

component!(Elapsed);

impl Elapsed {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            since: 0.0,
        }
    }

    pub fn since(mut self, since: f64) -> Self {
        self.since = since;
        self
    }
}

impl RenderOnce for Elapsed {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { since, .. } = self;

        let now = use_now(window, cx, 250, true);
        let elapsed = now() - since;
        let text = format_clock(elapsed);
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .w_9()
                    .flex_shrink_0()
                    .text_right()
                    .text_xs()
                    .line_height(rems(1.0))
                    .tabular(),
            )
            .child(text)
    }
}

struct RecordingDot {
    key: Key,
    is_blinking: bool,
}

component!(RecordingDot);

impl RecordingDot {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_blinking: false,
        }
    }

    pub fn is_blinking(mut self, is_blinking: bool) -> Self {
        self.is_blinking = is_blinking;
        self
    }
}

impl RenderOnce for RecordingDot {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { is_blinking, .. } = self;

        let blink = blink_look_of(is_blinking);
        let looks = cn([
            Look::new()
                .bg(theme().destructive)
                .size_2()
                .flex_shrink_0()
                .rounded_full(),
            blink,
        ]);
        div().look(looks).data("aria-hidden", true)
    }
}

struct StripRow {
    key: Key,
    phase: Phase,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_cancel_pressed: bool,
    is_on_screen: bool,
    recording_since: f64,
    is_demonstrated: bool,
    on_cancel: EventHandler<()>,
    on_dismiss: EventHandler<()>,
}

component!(StripRow);

impl StripRow {
    #[track_caller]
    pub fn new(phase: Phase, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            phase,
            presence,
            motion,
            is_cancel_pressed: false,
            is_on_screen: false,
            recording_since: 0.0,
            is_demonstrated: false,
            on_cancel: Callback::new(|_| {}),
            on_dismiss: Callback::new(|_| {}),
        }
    }

    pub fn is_cancel_pressed(mut self, is_cancel_pressed: bool) -> Self {
        self.is_cancel_pressed = is_cancel_pressed;
        self
    }

    pub fn is_on_screen(mut self, is_on_screen: bool) -> Self {
        self.is_on_screen = is_on_screen;
        self
    }

    pub fn recording_since(mut self, recording_since: f64) -> Self {
        self.recording_since = recording_since;
        self
    }

    pub fn is_demonstrated(mut self, is_demonstrated: bool) -> Self {
        self.is_demonstrated = is_demonstrated;
        self
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(()) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }

    pub fn on_dismiss(mut self, on_dismiss: impl Fn(()) + 'static) -> Self {
        self.on_dismiss = Callback::new(on_dismiss);
        self
    }
}

impl RenderOnce for StripRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            phase,
            presence,
            motion,
            is_cancel_pressed,
            is_on_screen,
            recording_since,
            is_demonstrated,
            on_cancel,
            on_dismiss,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let style = presence.look();
        match phase {
            Phase::Recording => {
                let cancel_looks = cn([
                    Look::new().text_color(theme().muted_foreground).gap_1p5(),
                    pressed_quiet_of(is_cancel_pressed),
                ]);
                div()
                    .look(cn([
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .items_center()
                            .gap_2p5(),
                        style,
                    ]))
                    .child(RecordingDot::new().is_blinking(is_on_screen))
                    .child(
                        LevelBars::new()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .justify_end()
                                    .overflow_hidden(),
                            )
                            .is_active(is_on_screen)
                            .count(BAR_COUNT)
                            .seed(0.8),
                    )
                    .child(Elapsed::new().since(recording_since))
                    .child(
                        Button::new()
                            .look(cancel_looks)
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_cancel.call(()))
                            .aria_keyshortcuts("Escape")
                            .child("Cancel")
                            .child(
                                Kbd::new()
                                    .look(
                                        Look::new()
                                            .hidden()
                                            .at_container(px(320.0), |look| look.flex()),
                                    )
                                    .data("aria-hidden", true)
                                    .child("Esc"),
                            ),
                    )
                    .carried(presence)
                    .into_any_element()
            }
            Phase::Transcribing => div()
                .look(cn([
                    Look::new()
                        .flex()
                        .min_w_0()
                        .flex_1()
                        .items_center()
                        .justify_between()
                        .gap_2(),
                    style,
                ]))
                .child(
                    div()
                        .look(Look::new())
                        .data("aria-hidden", hidden_if(is_demonstrated).is_some())
                        .child(TextLoader::new().text("Transcribing").size(LoaderSize::Sm)),
                )
                .child(
                    Button::new()
                        .look(Look::new().text_color(theme().muted_foreground))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_click(move |_| on_cancel.call(()))
                        .child("Cancel"),
                )
                .carried(presence)
                .into_any_element(),
            Phase::Writing => div()
                .look(cn([
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .flex_1()
                        .text_xs()
                        .line_height(rems(1.0)),
                    style,
                ]))
                .child("Adding the words at the caret")
                .carried(presence)
                .into_any_element(),
            Phase::Failed => div()
                .look(cn([
                    Look::new()
                        .flex()
                        .min_w_0()
                        .flex_1()
                        .flex_wrap()
                        .items_center()
                        .gap_x_2()
                        .gap_y_1(),
                    style,
                ]))
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().destructive_ink)
                                .flex()
                                .min_w_0()
                                .flex_1()
                                .items_start()
                                .gap_1p5()
                                .text_xs()
                                .line_height(rems(1.25)),
                        )
                        .child(
                            CircleAlertIcon::new()
                                .look(Look::new().mt_0p5().size_3p5().flex_shrink_0()),
                        )
                        .child(SHORT_FAILURE),
                )
                .child(
                    div().look(Look::new().flex().items_center().gap_1()).child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_dismiss.call(()))
                            .child("Dismiss"),
                    ),
                )
                .carried(presence)
                .into_any_element(),
            Phase::Idle => div()
                .look(cn([
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .flex_1()
                        .truncate()
                        .text_xs()
                        .line_height(rems(1.0)),
                    style,
                ]))
                .child("Press the microphone, or Space on it, to dictate")
                .carried(presence)
                .into_any_element(),
        }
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

struct DictationField {
    key: Key,
    notes: Signal<String>,
    handle: CopyValue<Option<DictationHandle>>,
    is_demonstrated: bool,
}

component!(DictationField);

impl DictationField {
    #[track_caller]
    pub fn new(notes: Signal<String>, handle: CopyValue<Option<DictationHandle>>) -> Self {
        Self {
            key: Key::here(),
            notes,
            handle,
            is_demonstrated: false,
        }
    }

    pub fn is_demonstrated(mut self, is_demonstrated: bool) -> Self {
        self.is_demonstrated = is_demonstrated;
        self
    }
}

impl RenderOnce for DictationField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            notes,
            handle,
            is_demonstrated,
            ..
        } = self;

        let (pressed, press) = use_press::<PressKey>(window, cx);
        let gate = try_use_context::<ClockGateContext>(window, cx);
        let is_on_screen = match gate {
            Some(ClockGateContext(is_open)) => is_open(),
            None => true,
        };
        let field_id = use_id(window, cx);
        let kept_id = field_id.clone();
        let key_name = key_name_in(&field_id);
        let dictation = Dictation {
            notes,
            phase: use_signal(window, cx, || Phase::Idle),
            recording_since: use_signal(window, cx, || 0.0),
            added: use_signal(window, cx, String::new),
            timeouts: use_timeouts(window, cx),
            selection: use_hook(window, cx, || CopyValue::new(None)),
            insert_at: use_hook(window, cx, || CopyValue::new(CaretRange::default())),
            request: use_hook(window, cx, || CopyValue::new(0)),
            field_id: use_hook(window, cx, || CopyValue::new(kept_id)),
            is_demonstrated: use_hook(window, cx, || CopyValue::new(false)),
        };
        let demonstrated = dictation.is_demonstrated;
        demonstrated.set(is_demonstrated);
        use_hook(window, cx, move || {
            let kept = handle;
            let actions = DictationHandle {
                press,
                press_key: Callback::new(move |()| dictation.press_key()),
                cancel: Callback::new(move |()| dictation.cancel()),
            };
            kept.set(Some(actions));
        });
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = rise_presence_of(should_reduce_motion());
        let phase = (dictation.phase)();
        let strip_list = use_swap(window, cx, &phase, phase_key_of);
        let rows = strip_list.rows();
        let is_recording = phase == Phase::Recording;
        let is_busy = is_busy_phase(phase);
        let is_locked = is_recording || is_busy;
        let is_cancel_pressed = pressed() == Some(PressKey::Cancel);
        let is_key_pressed = pressed() == Some(PressKey::Key);
        let busy_look = busy_look_of(is_busy);
        let key_looks = cn([busy_look, pressed_solid_of(is_key_pressed)]);
        let recording_since = (dictation.recording_since)();
        let added = (dictation.added)();
        let announcement = announcement_of(phase, added);
        let message = spoken_unless(is_demonstrated, &announcement).to_string();
        let handle_escape = move |event: KeyDownEvent| {
            if html::key_of(&event) != WebKey::Escape {
                return;
            }
            let current = *dictation.phase.peek();
            let is_recording = current == Phase::Recording;
            let is_transcribing = current == Phase::Transcribing;
            let can_cancel = is_recording || is_transcribing;
            if !can_cancel {
                return;
            }
            prevent_default();
            dictation.cancel();
        };
        html::tag()
            .look(field_look())
            .on_key_down(handle_escape)
            .child(
                html::label()
                    .look(Look::new().sr_only())
                    .r#for(field_id.clone())
                    .child(FIELD_LABEL),
            )
            .child(
                div()
                    .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                        control::handle(window, cx, || dictation.remember_caret());
                    })
                    .child(
                        Textarea::new()
                            .look(textarea_look())
                            .value(notes())
                            .on_value_change(move |text: String| notes.set(text))
                            .on_key_up(move |_| dictation.remember_caret())
                            .id(field_id)
                            .rows(2)
                            .placeholder(PLACEHOLDER)
                            .readonly(is_locked),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().min_h_8().items_center().gap_2().pl_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .relative()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .items_center(),
                            )
                            .children(rows.into_iter().map(|row| {
                                StripRow::new(row.key, row.presence, motion)
                                    .key(row.key.to_string())
                                    .is_cancel_pressed(is_cancel_pressed)
                                    .is_on_screen(is_on_screen)
                                    .recording_since(recording_since)
                                    .is_demonstrated(is_demonstrated)
                                    .on_cancel(move |()| dictation.cancel())
                                    .on_dismiss(move |()| dictation.dismiss())
                            })),
                    )
                    .child(
                        Button::new()
                            .look(key_looks)
                            .id(key_name)
                            .size(ButtonSize::Icon)
                            .aria_label(key_label_of(phase))
                            .disabled(is_busy)
                            .focusable_when_disabled(true)
                            .on_click(move |_| dictation.press_key())
                            .child(
                                AnimatedSize::new()
                                    .r#as(AnimatedSizeAs::Span)
                                    .axis(SizeAxis::Width)
                                    .child(
                                        Swap::new()
                                            .swap_key(key_name_of(phase))
                                            .content(move || key_glyph_of(phase)),
                                    ),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message))
    }
}

fn act(handle: CopyValue<Option<DictationHandle>>, run: impl Fn(DictationHandle)) {
    let found = handle.try_peek().map(|kept| kept.clone());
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

pub struct Voice03 {
    key: Key,
}

component!(Voice03);
ndekoui_gpui::default_new!(Voice03);

#[allow(dead_code)]
impl Voice03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Voice03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let notes = use_signal(window, cx, || START_TEXT.to_string());
        let round = use_signal(window, cx, || 0_u32);
        let handle = use_hook(window, cx, || CopyValue::new(None::<DictationHandle>));
        let autoplay = use_autoplay(
            window,
            cx,
            steps_of(round(), handle),
            AutoplayOptions::new().loop_after(2600.0).on_reset(move || {
                notes.set(START_TEXT.to_string());
                *round.write() += 1;
            }),
        );
        let kept = use_kept_height(window, cx);
        div()
            .look(
                cn([
                    Look::new().flex().w_full().max_w(rems(26.0)).flex_col().gap_2(),
                    Look::new().min_h(kept.min_height()),
                ]),
            )
            .child(
                ClockGate::new()
                    .is_active(autoplay.is_in_view())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .px_1()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Meeting notes"),
                    )
                    .child(
                        DictationField::new(notes, handle)
                            .is_demonstrated(autoplay.is_autoplaying()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .px_1()
                                    .text_size(px(11.0)),
                            )
                            .child(
                                "Illustrative: the levels and the words are simulated, no microphone is used",
                            ),
                    ),
            )
            .child(autoplay.probe())
            .child(kept.probe())
    }
}

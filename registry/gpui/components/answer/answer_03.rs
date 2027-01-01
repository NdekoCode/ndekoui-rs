use gpui::{ClickEvent, Role};
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    ChevronLeftIcon, ChevronRightIcon, CopyIcon, EllipsisIcon, RefreshCwIcon, RotateCcwIcon,
    Share2Icon, ThumbsDownIcon, ThumbsUpIcon, TriangleAlertIcon, Volume2Icon,
};
use ndekoui_gpui::motion::{
    EASE_IN_OUT, Length, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_row_presence, use_swap,
};
use ndekoui_gpui::popover::PopoverTrigger as PopoverTriggerPrimitive;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};
use crate::components::lib::motion_presets::{FADE, SPRING, row_presence_of};
use crate::components::lib::words::{count_of, leading_space_of, words_of};
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_message::MessageActions;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator,
};
use crate::components::ui::level_bars::LevelBars;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTitle, Side,
};
use crate::components::ui::textarea::Textarea;
use crate::components::ui::toggle::{Toggle, ToggleSize, ToggleVariant};
use crate::components::ui::tooltip::{
    Tooltip, TooltipContent, TooltipMenuTrigger, TooltipTrigger, TriggerRender,
};

use super::parts::copy_action::CopyAction;
use super::parts::lab_tile::LabTile;
use super::parts::labs::LabId;

fn root_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .max_w(rems(32.0))
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn bubble_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .max_w(relative(0.85))
        .rounded(theme().radius_xl)
        .px_3p5()
        .py_2()
        .text_sm()
        .line_height(relative(1.625))
        .balance()
        .dark(|look| look.bg(theme().foreground.opacity(0.07)))
}

fn body_look() -> Look {
    Look::new()
        .text_sm()
        .line_height(relative(1.625))
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn sentence_look() -> Look {
    Look::new()
        .rounded(px(4.0))
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn reported_look() -> Look {
    Look::new()
        .bg(theme().destructive.opacity(0.1))
        .text_color(theme().destructive_ink)
        .flex()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .py_1p5()
        .pl_2p5()
        .pr_1p5()
        .text_xs()
        .line_height(rems(1.0))
}

fn action_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .when_data("aria-pressed", |look| {
            look.bg(theme().primary.opacity(0.1))
                .text_color(theme().primary_ink)
        })
}

fn version_button_look() -> Look {
    Look::new().text_color(theme().muted_foreground).size_6()
}

fn read_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .h_7()
        .min_w_7()
        .px_1p5()
}

fn reading_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .text_color(theme().primary_ink)
}

const FEEDBACK_REASONS: [&str; 5] = [
    "Not accurate",
    "Out of date",
    "Too long",
    "Missed the question",
    "Hard to follow",
];

const SENDING_MS: u64 = 600;

const THANKS_MS: u64 = 900;

const VERSION_TEXTS: [[&str; 3]; 4] = [
    [
        "The flat fee of 18.40 EUR per pallet starts on 1 October and only covers orders of 40 pallets or more.",
        "Smaller orders keep the tiered rate, which starts at 15.90 EUR.",
        "If most of your orders stay under 40 pallets, your price does not change until the contract renews.",
    ],
    [
        "From 1 October, Brightmoor bills 18.40 EUR per pallet on orders of 40 pallets and up.",
        "Below that, the tiers stay, from 15.90 EUR.",
        "A quick check: if your usual order is under 40 pallets, nothing changes for you.",
    ],
    [
        "In short, 40 pallets or more now costs a flat 18.40 EUR each, starting 1 October.",
        "Under 40, the old tiers from 15.90 EUR still apply.",
        "Most small buyers will not see a difference on their invoices.",
    ],
    [
        "Nothing changes for small orders.",
        "The new flat fee of 18.40 EUR per pallet only applies from 40 pallets, from 1 October.",
        "Orders under that keep the tiered rate starting at 15.90 EUR.",
    ],
];

const MAX_VERSIONS: usize = VERSION_TEXTS.len();

const REGENERATE_MS: u64 = 1100;

const WORD_READ_MS: u64 = 330;

const SHARE_LINK: &str = "https://chat.lumen.example/s/7fq2-pallet-fee";

const QUESTION: &str = "Does the new pallet fee change anything for small orders?";

const HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const FADE_TRANSITION: Transition = Transition::tween(0.15, EASE_IN_OUT);

const VERSION_ENTER: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        width: Some(Length::Px(0.0)),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        width: Some(Length::Auto),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        width: Some(Length::Px(0.0)),
        ..Target::NONE
    },
    transition: SPRING,
    delay: 0.0,
    exit_transition: SPRING,
    exit_delay: 0.0,
};

const QUIET_FADE: PresenceMotion = PresenceMotion {
    initial: HIDDEN,
    animate: SHOWN,
    exit: HIDDEN,
    transition: FADE_TRANSITION,
    delay: 0.0,
    exit_transition: FADE_TRANSITION,
    exit_delay: 0.0,
};

const BODY_SWAP: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: FADE,
    delay: 0.0,
    exit_transition: FADE,
    exit_delay: 0.0,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Feedback {
    Up,
    Down,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReadState {
    Idle,
    Reading,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Version {
    id: String,
    sentences: [&'static str; 3],
}

type SentReasons = (Vec<&'static str>, String);

fn send_labels() -> MorphLabels {
    MorphLabels::new("Send", "Sending", "Thanks")
}

fn read_label_of(state: ReadState) -> String {
    if state == ReadState::Reading {
        return "Stop reading".to_string();
    }
    "Read aloud".to_string()
}

fn read_key_of(state: ReadState) -> String {
    if state == ReadState::Reading {
        return "reading".to_string();
    }
    "idle".to_string()
}

fn with_reason(reasons: &[&'static str], reason: &'static str, is_on: bool) -> Vec<&'static str> {
    let mut others = reasons.to_vec();
    others.retain(|candidate| *candidate != reason);
    if is_on {
        others.push(reason);
    }
    others
}

fn regenerate_tooltip_of(can_regenerate: bool) -> String {
    if can_regenerate {
        return "Regenerate".to_string();
    }
    "This demo keeps four versions".to_string()
}

fn version_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return QUIET_FADE;
    }
    VERSION_ENTER
}

fn body_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return QUIET_FADE;
    }
    BODY_SWAP
}

fn version_of(index: usize) -> Version {
    let found = VERSION_TEXTS.get(index);
    let sentences = found.copied().unwrap_or(VERSION_TEXTS[0]);
    let number = index + 1;
    let id = format!("v{number}");
    Version { id, sentences }
}

fn version_line_of(index: usize, count: usize) -> String {
    let number = index + 1;
    format!("Version {number} of {count}")
}

fn text_of(version: &Version) -> String {
    version.sentences.join(" ")
}

fn markdown_of(version: &Version) -> String {
    let body = text_of(version);
    format!("**Claude**\n\n{body}")
}

fn read_times_of(sentences: &[&'static str]) -> (Vec<u64>, u64) {
    let mut starts = Vec::new();
    let mut elapsed = 0;
    for sentence in sentences {
        starts.push(elapsed);
        let words = words_of(sentence);
        let word_count = words.len() as u64;
        elapsed += word_count * WORD_READ_MS;
    }
    (starts, elapsed)
}

fn sentence_look_of(read_index: Option<usize>, index: usize) -> Look {
    let is_read = read_index == Some(index);
    if is_read {
        return cn([
            sentence_look(),
            Look::new().bg(theme().primary.opacity(0.1)),
        ]);
    }
    cn([sentence_look(), Look::new().bg(transparent_black())])
}

fn body_tone_of(is_regenerating: bool) -> Look {
    if is_regenerating {
        return Look::new().opacity(0.45);
    }
    Look::new().opacity(1.0)
}

fn feedback_line_of(feedback: Option<Feedback>) -> String {
    let line = match feedback {
        Some(Feedback::Up) => "Marked as a good answer",
        Some(Feedback::Down) => "Marked as a bad answer",
        None => "Feedback removed",
    };
    line.to_string()
}

fn pressed_text_of(pressed: Option<bool>) -> Option<String> {
    let is_pressed = pressed?;
    Some(is_pressed.to_string())
}

fn send_hint_of(can_send: bool) -> Option<&'static str> {
    if can_send {
        return None;
    }
    Some("Pick a reason or write a note")
}

fn action_button_look() -> Look {
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    cn([look, action_look()])
}

fn read_look_of(is_reading: bool) -> Look {
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
    if is_reading {
        return cn([look, read_button_look(), reading_look()]);
    }
    cn([look, read_button_look()])
}

fn regenerate_icon_look_of(is_regenerating: bool) -> Look {
    if is_regenerating {
        return cn([Look::new().size_3p5(), Look::new().animate(Animation::Spin)]);
    }
    Look::new().size_3p5()
}

fn read_glyph_of(is_reading: bool) -> AnyElement {
    if is_reading {
        return div()
            .look(Look::new().flex().items_center().gap_1p5())
            .child(
                LevelBars::new()
                    .look(Look::new().h_3p5().gap(px(2.0)))
                    .is_active(true)
                    .count(4)
                    .seed(1.7)
                    .bar_look(Look::new().w(px(2.0))),
            )
            .child(
                div()
                    .look(Look::new().text_xs().line_height(rems(1.0)))
                    .child("Stop"),
            )
            .into_any_element();
    }
    Volume2Icon::new()
        .look(Look::new().size_3p5())
        .into_any_element()
}

fn copy_and_say(text: String, line: &'static str, notice: Signal<String>) {
    spawn(async move {
        let is_copied = write_text(text).await;
        if is_copied {
            notice.set(line.to_string());
        }
    });
}

#[derive(Clone, Copy)]
struct AnswerState {
    version_count: Signal<usize>,
    version_index: Signal<usize>,
    is_regenerating: Signal<bool>,
    feedback: Signal<Option<Feedback>>,
    read_state: Signal<ReadState>,
    read_index: Signal<Option<usize>>,
    is_reported: Signal<bool>,
    notice: Signal<String>,
    regenerate_timers: Timeouts,
    read_timers: Timeouts,
}

impl AnswerState {
    fn say(self, line: &str) {
        self.notice.set(line.to_string());
    }

    fn current_version(self) -> Version {
        let index = *self.version_index.peek();
        version_of(index)
    }

    fn stop_reading(self) {
        self.read_timers.clear_all();
        self.read_state.set(ReadState::Idle);
        self.read_index.set(None);
    }

    fn finish_reading(self) {
        self.read_state.set(ReadState::Idle);
        self.read_index.set(None);
        self.say("Finished reading");
    }

    fn start_reading(self) {
        let version = self.current_version();
        let (starts, total) = read_times_of(&version.sentences);
        self.read_state.set(ReadState::Reading);
        self.read_index.set(Some(0));
        self.say("Reading the answer aloud");
        for (index, start) in starts.into_iter().enumerate() {
            let read_index = self.read_index;
            self.read_timers
                .schedule(move || read_index.set(Some(index)), start);
        }
        self.read_timers
            .schedule(move || self.finish_reading(), total);
    }

    fn toggle_read(self) {
        let is_reading = *self.read_state.peek() == ReadState::Reading;
        if is_reading {
            self.stop_reading();
            self.say("Stopped reading");
            return;
        }
        self.start_reading();
    }

    fn land_version(self, index: usize, count: usize) {
        self.version_count.set(count);
        self.version_index.set(index);
        self.is_regenerating.set(false);
        let line = version_line_of(index, count);
        self.say(&line);
    }

    fn regenerate(self) {
        let count = *self.version_count.peek();
        let is_full = count >= MAX_VERSIONS;
        let is_busy = *self.is_regenerating.peek();
        if is_full || is_busy {
            return;
        }
        self.stop_reading();
        self.is_regenerating.set(true);
        self.say("Writing a new version");
        let next_index = count;
        let next_count = next_index + 1;
        let land = move || self.land_version(next_index, next_count);
        self.regenerate_timers.schedule(land, REGENERATE_MS);
    }

    fn show_version(self, index: usize) {
        self.stop_reading();
        self.version_index.set(index);
        let count = *self.version_count.peek();
        let line = version_line_of(index, count);
        self.say(&line);
    }

    fn show_previous(self) {
        let current = *self.version_index.peek();
        let previous = current.saturating_sub(1);
        self.show_version(previous);
    }

    fn show_next(self) {
        let current = *self.version_index.peek();
        let next = current + 1;
        self.show_version(next);
    }

    fn change_feedback(self, next: Option<Feedback>) {
        self.feedback.set(next);
        let line = feedback_line_of(next);
        self.say(&line);
    }

    fn send_reasons(self, sent: SentReasons) {
        let (reasons, note) = sent;
        let has_note = !note.is_empty();
        if has_note {
            self.say("Thanks, your note was sent");
            return;
        }
        let count = count_of(reasons.len(), "reason", None);
        let line = format!("Thanks, {count} sent");
        self.say(&line);
    }

    fn share(self) {
        copy_and_say(SHARE_LINK.to_string(), "Share link copied", self.notice);
    }

    fn copy_markdown(self) {
        let version = self.current_version();
        let markdown = markdown_of(&version);
        copy_and_say(markdown, "Copied as Markdown", self.notice);
    }

    fn report(self) {
        self.is_reported.set(true);
        self.say("Answer reported");
    }

    fn undo_report(self) {
        self.is_reported.set(false);
        self.say("Report withdrawn");
    }
}

struct ReasonPanel {
    key: Key,
    on_send: EventHandler<SentReasons>,
    on_done: EventHandler<()>,
}

component!(ReasonPanel);

impl ReasonPanel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_send: Callback::new(|_| {}),
            on_done: Callback::new(|_| {}),
        }
    }

    pub fn on_send(mut self, on_send: impl Fn(SentReasons) + 'static) -> Self {
        self.on_send = Callback::new(on_send);
        self
    }

    pub fn on_done(mut self, on_done: impl Fn(()) + 'static) -> Self {
        self.on_done = Callback::new(on_done);
        self
    }
}

impl RenderOnce for ReasonPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            on_send, on_done, ..
        } = self;

        let reasons = use_signal(window, cx, Vec::<&'static str>::new);
        let note = use_signal(window, cx, String::new);
        let send_state = use_signal(window, cx, || MorphState::Idle);
        let timeouts = use_timeouts(window, cx);
        let note_id = use_id(window, cx);
        let label_for = note_id.clone();
        let chosen = reasons();
        let note_text = note();
        let trimmed_note = note_text.trim();
        let has_reason = !chosen.is_empty();
        let has_note = !trimmed_note.is_empty();
        let can_send = has_reason || has_note;
        let hint = send_hint_of(can_send);
        let send = {
            let can_send = can_send.clone();
            let note = note.clone();
            let reasons = reasons.clone();
            let send_state = send_state.clone();
            move |_: ClickEvent| {
                if !can_send {
                    return;
                }
                send_state.set(MorphState::Busy);
                let sent_reasons = reasons();
                let sent_text = note();
                let sent_note = sent_text.trim().to_string();
                let deliver = {
                    let on_send = on_send.clone();
                    let send_state = send_state.clone();
                    move || {
                        send_state.set(MorphState::Done);
                        on_send.call((sent_reasons, sent_note));
                    }
                };
                timeouts.schedule(deliver, SENDING_MS);
                let close_at = SENDING_MS + THANKS_MS;
                timeouts.schedule(
                    {
                        let on_done = on_done.clone();
                        move || on_done.call(())
                    },
                    close_at,
                );
            }
        };
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(PopoverTitle::new().child("What went wrong?"))
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().gap_1p5())
                    .role(Role::Group)
                    .aria_label("Reasons")
                    .children(FEEDBACK_REASONS.into_iter().map(|reason| {
                        Toggle::new()
                            .key(reason)
                            .look(Look::new().rounded_full().text_xs().line_height(rems(1.0)))
                            .variant(ToggleVariant::Outline)
                            .size(ToggleSize::Sm)
                            .pressed(chosen.contains(&reason))
                            .on_pressed_change({
                                let reasons = reasons.clone();
                                move |is_on: bool| {
                                    let current = reasons();
                                    let next = with_reason(&current, reason, is_on);
                                    reasons.set(next);
                                }
                            })
                            .child(reason)
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        html::label()
                            .look(
                                Look::new()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .r#for(label_for)
                            .child("Note ")
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .font_weight(FontWeight::NORMAL),
                                    )
                                    .child("(optional)"),
                            ),
                    )
                    .child(
                        Textarea::new()
                            .look(Look::new().min_h(rems(3.5)))
                            .id(note_id)
                            .value(note_text)
                            .on_value_change(move |text: String| note.set(text))
                            .placeholder("The fee starts in November, not October"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .children(hint),
                    )
                    .child(
                        MorphButton::new()
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .state(send_state())
                            .labels(send_labels())
                            .disabled(!can_send)
                            .on_click(send),
                    ),
            )
    }
}

struct ActionButton {
    key: Key,
    tooltip: String,
    label: String,
    look: Look,
    pressed: Option<bool>,
    disabled: bool,
    focusable_when_disabled: bool,
    on_press: EventHandler<()>,
    children: Vec<AnyElement>,
}

component!(ActionButton);

impl ActionButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            tooltip: String::new(),
            label: String::new(),
            look: Look::new(),
            pressed: None,
            disabled: false,
            focusable_when_disabled: false,
            on_press: Callback::new(|_| {}),
            children: Vec::new(),
        }
    }

    pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = tooltip.into();
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn focusable_when_disabled(mut self, focusable_when_disabled: bool) -> Self {
        self.focusable_when_disabled = focusable_when_disabled;
        self
    }

    pub fn on_press(mut self, on_press: impl Fn(()) + 'static) -> Self {
        self.on_press = Callback::new(on_press);
        self
    }
}

impl ParentElement for ActionButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ActionButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tooltip,
            label,
            look,
            pressed,
            disabled,
            focusable_when_disabled,
            on_press,
            children,
            ..
        } = self;

        let is_pressed = pressed_text_of(pressed);
        Tooltip::new()
            .child(
                TooltipTrigger::new()
                    .look(look)
                    .button_disabled(disabled)
                    .focusable_when_disabled(focusable_when_disabled)
                    .on_click(move |_| on_press.call(()))
                    .aria_label(label)
                    .aria_pressed(is_pressed.as_deref() == Some("true"))
                    .children(children),
            )
            .child(TooltipContent::new().child(tooltip))
    }
}

struct VersionSwitch {
    key: Key,
    index: usize,
    count: usize,
    on_previous: EventHandler<()>,
    on_next: EventHandler<()>,
}

component!(VersionSwitch);

impl VersionSwitch {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
            count: 0,
            on_previous: Callback::new(|_| {}),
            on_next: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn on_previous(mut self, on_previous: impl Fn(()) + 'static) -> Self {
        self.on_previous = Callback::new(on_previous);
        self
    }

    pub fn on_next(mut self, on_next: impl Fn(()) + 'static) -> Self {
        self.on_next = Callback::new(on_next);
        self
    }
}

impl RenderOnce for VersionSwitch {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            index,
            count,
            on_previous,
            on_next,
            ..
        } = self;

        let is_first = index == 0;
        let last = count.saturating_sub(1);
        let is_last = index == last;
        let number = index + 1;
        let position = number as f64;
        let total = count as f64;
        let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let looks = cn([look, version_button_look()]);
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .items_center()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(
                ActionButton::new()
                    .look(looks.clone())
                    .tooltip("Previous version")
                    .label("Previous version")
                    .disabled(is_first)
                    .on_press(move |event| on_previous.call(event))
                    .child(ChevronLeftIcon::new().look(Look::new().size_3p5())),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_9().justify_center().tabular())
                    .child(MotionNumber::new().value(position))
                    .child(
                        div()
                            .look(Look::new().px_0p5())
                            .data("aria-hidden", true)
                            .child("/"),
                    )
                    .child(div().look(Look::new().sr_only()).child(" of "))
                    .child(MotionNumber::new().value(total)),
            )
            .child(
                ActionButton::new()
                    .look(looks)
                    .tooltip("Next version")
                    .label("Next version")
                    .disabled(is_last)
                    .on_press(move |event| on_next.call(event))
                    .child(ChevronRightIcon::new().look(Look::new().size_3p5())),
            )
    }
}

fn bad_answer_trigger_of(trigger: TriggerRender, is_down: bool) -> AnyElement {
    let down_key = is_down.to_string();
    PopoverTriggerPrimitive::new()
        .look(action_button_look())
        .when_some(trigger.id, |button, id| button.id(id))
        .aria_label("Bad answer")
        .aria_pressed(is_down)
        .children(trigger.children)
        .child(
            Swap::new()
                .swap_key(down_key)
                .content(move || ThumbsDownIcon::new().look(Look::new().size_3p5())),
        )
        .into_any_element()
}

struct MessageActionBar {
    key: Key,
    copy_text: String,
    version_index: usize,
    version_count: usize,
    is_regenerating: bool,
    can_regenerate: bool,
    feedback: Option<Feedback>,
    read_state: ReadState,
    on_regenerate: EventHandler<()>,
    on_previous: EventHandler<()>,
    on_next: EventHandler<()>,
    on_feedback: EventHandler<Option<Feedback>>,
    on_send_reasons: EventHandler<SentReasons>,
    on_toggle_read: EventHandler<()>,
    on_share: EventHandler<()>,
    on_copy_markdown: EventHandler<()>,
    on_report: EventHandler<()>,
    on_copied: EventHandler<()>,
}

component!(MessageActionBar);

impl MessageActionBar {
    #[track_caller]
    pub fn new(read_state: ReadState) -> Self {
        Self {
            key: Key::here(),
            copy_text: String::new(),
            version_index: 0,
            version_count: 0,
            is_regenerating: false,
            can_regenerate: false,
            feedback: None,
            read_state,
            on_regenerate: Callback::new(|_| {}),
            on_previous: Callback::new(|_| {}),
            on_next: Callback::new(|_| {}),
            on_feedback: Callback::new(|_| {}),
            on_send_reasons: Callback::new(|_| {}),
            on_toggle_read: Callback::new(|_| {}),
            on_share: Callback::new(|_| {}),
            on_copy_markdown: Callback::new(|_| {}),
            on_report: Callback::new(|_| {}),
            on_copied: Callback::new(|_| {}),
        }
    }

    pub fn copy_text(mut self, copy_text: impl Into<String>) -> Self {
        self.copy_text = copy_text.into();
        self
    }

    pub fn version_index(mut self, version_index: usize) -> Self {
        self.version_index = version_index;
        self
    }

    pub fn version_count(mut self, version_count: usize) -> Self {
        self.version_count = version_count;
        self
    }

    pub fn is_regenerating(mut self, is_regenerating: bool) -> Self {
        self.is_regenerating = is_regenerating;
        self
    }

    pub fn can_regenerate(mut self, can_regenerate: bool) -> Self {
        self.can_regenerate = can_regenerate;
        self
    }

    pub fn feedback(mut self, feedback: Feedback) -> Self {
        self.feedback = Some(feedback);
        self
    }

    pub fn on_regenerate(mut self, on_regenerate: impl Fn(()) + 'static) -> Self {
        self.on_regenerate = Callback::new(on_regenerate);
        self
    }

    pub fn on_previous(mut self, on_previous: impl Fn(()) + 'static) -> Self {
        self.on_previous = Callback::new(on_previous);
        self
    }

    pub fn on_next(mut self, on_next: impl Fn(()) + 'static) -> Self {
        self.on_next = Callback::new(on_next);
        self
    }

    pub fn on_feedback(mut self, on_feedback: impl Fn(Option<Feedback>) + 'static) -> Self {
        self.on_feedback = Callback::new(on_feedback);
        self
    }

    pub fn on_send_reasons(mut self, on_send_reasons: impl Fn(SentReasons) + 'static) -> Self {
        self.on_send_reasons = Callback::new(on_send_reasons);
        self
    }

    pub fn on_toggle_read(mut self, on_toggle_read: impl Fn(()) + 'static) -> Self {
        self.on_toggle_read = Callback::new(on_toggle_read);
        self
    }

    pub fn on_share(mut self, on_share: impl Fn(()) + 'static) -> Self {
        self.on_share = Callback::new(on_share);
        self
    }

    pub fn on_copy_markdown(mut self, on_copy_markdown: impl Fn(()) + 'static) -> Self {
        self.on_copy_markdown = Callback::new(on_copy_markdown);
        self
    }

    pub fn on_report(mut self, on_report: impl Fn(()) + 'static) -> Self {
        self.on_report = Callback::new(on_report);
        self
    }

    pub fn on_copied(mut self, on_copied: impl Fn(()) + 'static) -> Self {
        self.on_copied = Callback::new(on_copied);
        self
    }
}

impl RenderOnce for MessageActionBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            copy_text,
            version_index,
            version_count,
            is_regenerating,
            can_regenerate,
            feedback,
            read_state,
            on_regenerate,
            on_previous,
            on_next,
            on_feedback,
            on_send_reasons,
            on_toggle_read,
            on_share,
            on_copy_markdown,
            on_report,
            on_copied,
            ..
        } = self;

        let is_reason_open = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let is_up = feedback == Some(Feedback::Up);
        let is_down = feedback == Some(Feedback::Down);
        let is_reading = read_state == ReadState::Reading;
        let has_versions = version_count > 1;
        let is_full = !can_regenerate;
        let is_regenerate_off = is_full || is_regenerating;
        let read_label = read_label_of(read_state);
        let read_key = read_key_of(read_state);
        let regenerate_tooltip = regenerate_tooltip_of(can_regenerate);
        let regenerate_icon_look = regenerate_icon_look_of(is_regenerating);
        let read_look = read_look_of(is_reading);
        let up_key = is_up.to_string();
        let version_motion = version_motion_of(reduce);
        let versions = use_presence(window, cx, has_versions, version_motion);
        let press_up = {
            let is_reason_open = is_reason_open.clone();
            let is_up = is_up.clone();
            let on_feedback = on_feedback.clone();
            move |()| {
                is_reason_open.set(false);
                if is_up {
                    on_feedback.call(None);
                    return;
                }
                on_feedback.call(Some(Feedback::Up));
            }
        };
        let change_reason_open = {
            let is_down = is_down.clone();
            let is_reason_open = is_reason_open.clone();
            move |(next_open, _reason): (bool, OpenChangeReason)| {
                if !next_open {
                    is_reason_open.set(false);
                    return;
                }
                if is_down {
                    on_feedback.call(None);
                    return;
                }
                on_feedback.call(Some(Feedback::Down));
                is_reason_open.set(true);
            }
        };
        let bad_answer = use_callback(window, cx, move |trigger: TriggerRender| {
            bad_answer_trigger_of(trigger, is_down)
        });
        MessageActions::new()
            .look(Look::new().ml_neg_1p5().flex_wrap())
            .child(
                CopyAction::new()
                    .text(copy_text)
                    .label("Copy the answer")
                    .tooltip("Copy")
                    .on_copied(move |event| on_copied.call(event)),
            )
            .child(
                ActionButton::new()
                    .look(action_button_look())
                    .tooltip(regenerate_tooltip)
                    .label("Regenerate the answer")
                    .disabled(is_regenerate_off)
                    .focusable_when_disabled(true)
                    .on_press(move |event| on_regenerate.call(event))
                    .child(RefreshCwIcon::new().look(regenerate_icon_look)),
            )
            .when(versions.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([Look::new().flex().overflow_hidden(), versions.look()]))
                        .child(
                            VersionSwitch::new()
                                .index(version_index)
                                .count(version_count)
                                .on_previous(move |event| on_previous.call(event))
                                .on_next(move |event| on_next.call(event)),
                        )
                        .carried(versions),
                )
            })
            .child(
                ActionButton::new()
                    .look(action_button_look())
                    .tooltip("Good answer")
                    .label("Good answer")
                    .pressed(is_up)
                    .on_press(press_up)
                    .child(
                        Swap::new()
                            .swap_key(up_key)
                            .content(move || ThumbsUpIcon::new().look(Look::new().size_3p5())),
                    ),
            )
            .child(
                Popover::new()
                    .open(is_reason_open())
                    .on_open_change(change_reason_open)
                    .child(
                        Tooltip::new()
                            .child(
                                TooltipTrigger::new()
                                    .render(Callback::new(move |event| bad_answer.call(event))),
                            )
                            .child(TooltipContent::new().child("Bad answer")),
                    )
                    .child(
                        PopoverContent::new()
                            .look(Look::new().w_80().max_w(vw(100.0) + px(-32.0)))
                            .side(Side::Bottom)
                            .align(Align::Start)
                            .child(
                                ReasonPanel::new()
                                    .on_send(move |event| on_send_reasons.call(event))
                                    .on_done(move |()| is_reason_open.set(false)),
                            ),
                    ),
            )
            .child(
                ActionButton::new()
                    .look(read_look)
                    .tooltip(read_label.clone())
                    .label(read_label)
                    .on_press(move |event| on_toggle_read.call(event))
                    .child(
                        AnimatedSize::new()
                            .r#as(AnimatedSizeAs::Span)
                            .axis(SizeAxis::Width)
                            .content_look(Look::new().flex().items_center().justify_center())
                            .child(
                                Swap::new()
                                    .swap_key(read_key)
                                    .content(move || read_glyph_of(is_reading)),
                            ),
                    ),
            )
            .child(
                DropdownMenu::new()
                    .child(
                        Tooltip::new()
                            .child(
                                TooltipMenuTrigger::new()
                                    .look(action_button_look())
                                    .aria_label("More actions")
                                    .child(EllipsisIcon::new().look(Look::new().size_3p5())),
                            )
                            .child(TooltipContent::new().child("More")),
                    )
                    .child(
                        DropdownMenuContent::new()
                            .look(Look::new().min_w_48())
                            .align(Align::End)
                            .child(
                                DropdownMenuItem::new()
                                    .on_click(move |_| on_share.call(()))
                                    .child(Share2Icon::new())
                                    .child("Share"),
                            )
                            .child(
                                DropdownMenuItem::new()
                                    .on_click(move |_| on_copy_markdown.call(()))
                                    .child(CopyIcon::new())
                                    .child("Copy as Markdown"),
                            )
                            .child(DropdownMenuSeparator::new())
                            .child(
                                DropdownMenuItem::new()
                                    .variant(DropdownMenuItemVariant::Destructive)
                                    .on_click(move |_| on_report.call(()))
                                    .child(TriangleAlertIcon::new())
                                    .child("Report"),
                            ),
                    ),
            )
    }
}

struct BodyRow {
    key: Key,
    version: Version,
    presence: PresenceRow,
    motion: PresenceMotion,
    read_index: Option<usize>,
    is_regenerating: bool,
}

component!(BodyRow);

impl BodyRow {
    #[track_caller]
    pub fn new(version: Version, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            version,
            presence,
            motion,
            read_index: None,
            is_regenerating: false,
        }
    }

    pub fn read_index(mut self, read_index: usize) -> Self {
        self.read_index = Some(read_index);
        self
    }

    pub fn is_regenerating(mut self, is_regenerating: bool) -> Self {
        self.is_regenerating = is_regenerating;
        self
    }
}

impl RenderOnce for BodyRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            version,
            presence,
            motion,
            read_index,
            is_regenerating,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let tone = body_tone_of(is_regenerating);
        let looks = cn([body_look(), tone]);
        let sentences = version.sentences.into_iter().enumerate();
        let words = sentences.flat_map(|(index, sentence)| {
            let space = leading_space_of(index).into_any_element();
            let mut words = html::words(sentence, sentence_look_of(read_index, index));
            words.insert(0, space);
            words
        });
        html::sentence()
            .look(cn([looks, presence.look()]))
            .children(words)
            .carried(presence)
    }
}

pub struct Answer03 {
    key: Key,
}

component!(Answer03);
ndekoui_gpui::default_new!(Answer03);

#[allow(dead_code)]
impl Answer03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Answer03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = AnswerState {
            version_count: use_signal(window, cx, || 1_usize),
            version_index: use_signal(window, cx, || 0_usize),
            is_regenerating: use_signal(window, cx, || false),
            feedback: use_signal(window, cx, || None::<Feedback>),
            read_state: use_signal(window, cx, || ReadState::Idle),
            read_index: use_signal(window, cx, || None::<usize>),
            is_reported: use_signal(window, cx, || false),
            notice: use_signal(window, cx, String::new),
            regenerate_timers: use_timeouts(window, cx),
            read_timers: use_timeouts(window, cx),
        };
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let body_motion = body_motion_of(reduce);
        let row_motion = row_presence_of(reduce);
        let index = (state.version_index)();
        let count = (state.version_count)();
        let is_regenerating = (state.is_regenerating)();
        let read_index = (state.read_index)();
        let is_reported = (state.is_reported)();
        let notice = (state.notice)();
        let version = version_of(index);
        let can_regenerate = count < MAX_VERSIONS;
        let version_words = version_line_of(index, count);
        let copy_text = text_of(&version);
        let body_list = use_swap(window, cx, &version, |current: &Version| current.id.clone());
        let body_rows = body_list.rows();
        let reported = use_presence(window, cx, is_reported, row_motion);
        div()
            .look(root_look())
            .child(
                div()
                    .look(Look::new().flex().justify_end())
                    .child(div().look(bubble_look()).child(QUESTION)),
            )
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_2p5())
                    .child(LabTile::new(LabId::Anthropic).look(Look::new().mt_0p5()))
                    .child(
                        div()
                            .look(
                                Look::new().flex().min_w_0().flex_1().flex_col().gap_2(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Claude"),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new())
                                            .data("aria-hidden", true)
                                            .child("·"),
                                    )
                                    .child(WordRoll::new().text(version_words)),
                            )
                            .child(
                                AnimatedSize::new()
                                    .child(
                                        div()
                                            .look(Look::new().relative())
                                            .children(
                                                body_rows
                                                    .into_iter()
                                                    .map(|row| {
                                                        BodyRow::new(row.item, row.presence, body_motion)
                                                            .key(row.key.clone())
                                                            .when_some(
                                                                read_index,
                                                                |parent, read_index| parent.read_index(read_index),
                                                            )
                                                            .is_regenerating(is_regenerating)
                                                    }),
                                            ),
                                    ),
                            )
                            .child(
                                MessageActionBar::new((state.read_state)())
                                    .copy_text(copy_text)
                                    .version_index(index)
                                    .version_count(count)
                                    .is_regenerating(is_regenerating)
                                    .can_regenerate(can_regenerate)
                                    .when_some(
                                        (state.feedback)(),
                                        |parent, feedback| parent.feedback(feedback),
                                    )
                                    .on_regenerate({
                                        let state = state.clone();
                                        move |()| state.regenerate()
                                    })
                                    .on_previous({
                                        let state = state.clone();
                                        move |()| state.show_previous()
                                    })
                                    .on_next({
                                        let state = state.clone();
                                        move |()| state.show_next()
                                    })
                                    .on_feedback({
                                        let state = state.clone();
                                        move |next: Option<Feedback>| state.change_feedback(next)
                                    })
                                    .on_send_reasons({
                                        let state = state.clone();
                                        move |sent: SentReasons| state.send_reasons(sent)
                                    })
                                    .on_toggle_read({
                                        let state = state.clone();
                                        move |()| state.toggle_read()
                                    })
                                    .on_share({
                                        let state = state.clone();
                                        move |()| state.share()
                                    })
                                    .on_copy_markdown({
                                        let state = state.clone();
                                        move |()| state.copy_markdown()
                                    })
                                    .on_report({
                                        let state = state.clone();
                                        move |()| state.report()
                                    })
                                    .on_copied({
                                        let state = state.clone();
                                        move |()| state.say("Answer copied")
                                    }),
                            )
                            .when(
                                reported.is_mounted(),
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(cn([Look::new().overflow_hidden(), reported.look()]))
                                                .child(
                                                    div()
                                                        .look(reported_look())
                                                        .child(
                                                            TriangleAlertIcon::new()
                                                                .look(Look::new().size_3p5().flex_shrink_0()),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(Look::new().min_w_0().flex_1())
                                                                .child("Reported. Someone will review this answer."),
                                                        )
                                                        .child(
                                                            Button::new()
                                                                .look(Look::new().h_6().px_2())
                                                                .r#type("button")
                                                                .variant(ButtonVariant::Ghost)
                                                                .size(ButtonSize::Sm)
                                                                .on_click(move |_| state.undo_report())
                                                                .child(RotateCcwIcon::new().look(Look::new().size_3p5()))
                                                                .child("Undo"),
                                                        ),
                                                )
                                                .carried(reported),
                                        )
                                },
                            ),
                    ),
            )
            .child(LiveRegion::new().message(notice))
    }
}

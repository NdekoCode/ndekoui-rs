use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::icons::{
    ChevronLeftIcon, ChevronRightIcon, CopyIcon, EllipsisIcon, RefreshCwIcon, RotateCcwIcon,
    Share2Icon, ThumbsDownIcon, ThumbsUpIcon, TriangleAlertIcon, Volume2Icon,
};
use ndekoui_dioxus::motion::{
    EASE_IN_OUT, Length, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_row_presence, use_swap,
};
use ndekoui_dioxus::popover::PopoverTrigger as PopoverTriggerPrimitive;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::motion_number::MotionNumber;
use crate::components::motion_word_roll::WordRoll;
use crate::components::use_timeouts::{Timeouts, use_timeouts};
use crate::components::motion_presets::{FADE, SPRING, row_presence_of};
use crate::components::words::{count_of, leading_space_of, words_of};
use crate::components::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::chat_message::MessageActions;
use crate::components::chat_motion::Swap;
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator,
};
use crate::components::level_bars::LevelBars;
use crate::components::live_region::LiveRegion;
use crate::components::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTitle, Side,
};
use crate::components::textarea::Textarea;
use crate::components::toggle::{Toggle, ToggleSize, ToggleVariant};
use crate::components::tooltip::{
    Tooltip, TooltipContent, TooltipMenuTrigger, TooltipTrigger, TriggerRender,
};

use self::parts::copy_action::CopyAction;
use self::parts::lab_tile::LabTile;
use self::parts::labs::LabId;

const ROOT: &str = "bg-card hairline-ring ring-border flex w-full max-w-[32rem] flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const BUBBLE: &str = "bg-foreground/[0.05] dark:bg-foreground/[0.07] max-w-[85%] rounded-xl px-3.5 py-2 text-sm leading-relaxed text-balance";

const BODY: &str = "text-sm leading-relaxed transition-opacity duration-200";

const SENTENCE: &str = "rounded-[4px] box-decoration-clone transition-colors duration-200";

const REPORTED: &str = "bg-destructive/10 text-destructive-ink flex items-center gap-2 rounded-lg py-1.5 ps-2.5 pe-1.5 text-xs";

const ACTION: &str =
    "text-muted-foreground aria-pressed:bg-primary/10 aria-pressed:text-primary-ink";

const VERSION_BUTTON: &str = "text-muted-foreground size-6";

const READ_BUTTON: &str = "text-muted-foreground h-7 min-w-7 px-1.5";

const READING: &str = "bg-primary/10 text-primary-ink";

/// The attribute an element popups anchor to carries.
const ANCHOR_MARK: &str = "data-ndekoui-anchor";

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

/// One written version of the answer.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Version {
    id: String,
    sentences: [&'static str; 3],
}

/// The reasons and the note a bad answer is sent with.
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

/// When each sentence starts being read, and when the reading ends.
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

fn sentence_class_of(read_index: Option<usize>, index: usize) -> String {
    let is_read = read_index == Some(index);
    if is_read {
        return cn(&[SENTENCE, "bg-primary/10"]);
    }
    cn(&[SENTENCE, "bg-transparent"])
}

fn body_tone_of(is_regenerating: bool) -> &'static str {
    if is_regenerating {
        return "opacity-45";
    }
    "opacity-100"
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

fn action_look() -> String {
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    cn(&[&look, ACTION])
}

fn read_class_of(is_reading: bool) -> String {
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
    if is_reading {
        return cn(&[&look, READ_BUTTON, READING]);
    }
    cn(&[&look, READ_BUTTON])
}

fn regenerate_icon_class_of(is_regenerating: bool) -> String {
    if is_regenerating {
        return cn(&["size-3.5", "animate-spin"]);
    }
    "size-3.5".to_string()
}

fn read_glyph_of(is_reading: bool) -> Element {
    if is_reading {
        return rsx! {
            span { class: "flex items-center gap-1.5",
                LevelBars {
                    is_active: true,
                    count: 4,
                    seed: 1.7,
                    class: "h-3.5 gap-[2px]",
                    bar_class: "w-[2px]",
                }
                span { class: "text-xs", "Stop" }
            }
        };
    }
    rsx! {
        Volume2Icon { class: "size-3.5" }
    }
}

/// Every attribute but the tooltip's anchor mark: the button keeps the
/// popover's, since an element holds one value per attribute.
fn is_not_anchor_mark(attribute: &Attribute) -> bool {
    attribute.name != ANCHOR_MARK
}

/// Puts `text` on the clipboard, then says `line` once it is there.
fn copy_and_say(text: String, line: &'static str, mut notice: Signal<String>) {
    spawn(async move {
        let is_copied = write_text(text).await;
        if is_copied {
            notice.set(line.to_string());
        }
    });
}

/// What the answer holds and does, shared by its actions.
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
    fn say(mut self, line: &str) {
        self.notice.set(line.to_string());
    }

    fn current_version(self) -> Version {
        let index = *self.version_index.peek();
        version_of(index)
    }

    fn stop_reading(mut self) {
        self.read_timers.clear_all();
        self.read_state.set(ReadState::Idle);
        self.read_index.set(None);
    }

    fn finish_reading(mut self) {
        self.read_state.set(ReadState::Idle);
        self.read_index.set(None);
        self.say("Finished reading");
    }

    fn start_reading(mut self) {
        let version = self.current_version();
        let (starts, total) = read_times_of(&version.sentences);
        self.read_state.set(ReadState::Reading);
        self.read_index.set(Some(0));
        self.say("Reading the answer aloud");
        for (index, start) in starts.into_iter().enumerate() {
            let mut read_index = self.read_index;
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

    fn land_version(mut self, index: usize, count: usize) {
        self.version_count.set(count);
        self.version_index.set(index);
        self.is_regenerating.set(false);
        let line = version_line_of(index, count);
        self.say(&line);
    }

    fn regenerate(mut self) {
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

    fn show_version(mut self, index: usize) {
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

    fn change_feedback(mut self, next: Option<Feedback>) {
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

    fn report(mut self) {
        self.is_reported.set(true);
        self.say("Answer reported");
    }

    fn undo_report(mut self) {
        self.is_reported.set(false);
        self.say("Report withdrawn");
    }
}

/// The reasons and the note a bad answer is sent with.
#[component]
fn ReasonPanel(on_send: EventHandler<SentReasons>, on_done: EventHandler<()>) -> Element {
    let mut reasons = use_signal(Vec::<&'static str>::new);
    let mut note = use_signal(String::new);
    let mut send_state = use_signal(|| MorphState::Idle);
    let timeouts = use_timeouts();
    let note_id = use_id();
    let label_for = note_id.clone();
    let chosen = reasons();
    let note_text = note();
    let trimmed_note = note_text.trim();
    let has_reason = !chosen.is_empty();
    let has_note = !trimmed_note.is_empty();
    let can_send = has_reason || has_note;
    let hint = send_hint_of(can_send);
    let send = move |_: MouseEvent| {
        if !can_send {
            return;
        }
        send_state.set(MorphState::Busy);
        let sent_reasons = reasons();
        let sent_text = note();
        let sent_note = sent_text.trim().to_string();
        let deliver = move || {
            send_state.set(MorphState::Done);
            on_send.call((sent_reasons, sent_note));
        };
        timeouts.schedule(deliver, SENDING_MS);
        let close_at = SENDING_MS + THANKS_MS;
        timeouts.schedule(move || on_done.call(()), close_at);
    };
    rsx! {
        div { class: "flex flex-col gap-3",
            PopoverTitle { "What went wrong?" }
            div {
                role: "group",
                "aria-label": "Reasons",
                class: "flex flex-wrap gap-1.5",
                for reason in FEEDBACK_REASONS {
                    Toggle {
                        key: "{reason}",
                        variant: ToggleVariant::Outline,
                        size: ToggleSize::Sm,
                        pressed: chosen.contains(&reason),
                        on_pressed_change: move |is_on: bool| {
                            let current = reasons();
                            let next = with_reason(&current, reason, is_on);
                            reasons.set(next);
                        },
                        class: "rounded-full text-xs",
                        "{reason}"
                    }
                }
            }
            div { class: "flex flex-col gap-1.5",
                label { r#for: label_for, class: "text-xs font-medium",
                    "Note "
                    span { class: "text-muted-foreground font-normal", "(optional)" }
                }
                Textarea {
                    id: note_id,
                    value: note_text,
                    on_value_change: move |text: String| note.set(text),
                    placeholder: "The fee starts in November, not October",
                    class: "min-h-14",
                }
            }
            div { class: "flex items-center justify-between gap-3",
                p { class: "text-muted-foreground text-xs", {hint} }
                MorphButton {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    state: send_state(),
                    labels: send_labels(),
                    disabled: !can_send,
                    onclick: send,
                }
            }
        }
    }
}

/// An icon action under the answer, with its own tooltip: `MessageAction`
/// takes no press, so each action keeps a tooltip of its own.
#[component]
fn ActionButton(
    #[props(into)] tooltip: String,
    #[props(into)] label: String,
    #[props(into)] class: String,
    pressed: Option<bool>,
    #[props(default)] disabled: bool,
    #[props(default)] focusable_when_disabled: bool,
    on_press: EventHandler<()>,
    children: Element,
) -> Element {
    let is_pressed = pressed_text_of(pressed);
    rsx! {
        Tooltip {
            TooltipTrigger {
                class,
                button_disabled: disabled,
                focusable_when_disabled,
                onclick: move |_| on_press.call(()),
                aria_label: label,
                aria_pressed: is_pressed,
                {children}
            }
            TooltipContent { "{tooltip}" }
        }
    }
}

/// The previous and next buttons around "1 / 2".
#[component]
fn VersionSwitch(
    index: usize,
    count: usize,
    on_previous: EventHandler<()>,
    on_next: EventHandler<()>,
) -> Element {
    let is_first = index == 0;
    let last = count.saturating_sub(1);
    let is_last = index == last;
    let number = index + 1;
    let position = number as f64;
    let total = count as f64;
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let classes = cn(&[&look, VERSION_BUTTON]);
    rsx! {
        span { class: "text-muted-foreground flex items-center text-xs",
            ActionButton {
                tooltip: "Previous version",
                label: "Previous version",
                class: classes.clone(),
                disabled: is_first,
                on_press: on_previous,
                ChevronLeftIcon { class: "size-3.5" }
            }
            span { class: "inline-flex min-w-9 justify-center tabular-nums",
                MotionNumber { value: position }
                span { "aria-hidden": "true", class: "px-0.5", "/" }
                span { class: "sr-only", " of " }
                MotionNumber { value: total }
            }
            ActionButton {
                tooltip: "Next version",
                label: "Next version",
                class: classes,
                disabled: is_last,
                on_press: on_next,
                ChevronRightIcon { class: "size-3.5" }
            }
        }
    }
}

/// The "Bad answer" button: the trigger of its tooltip and of the reasons
/// popover at once, as React's `MessageAction` around a `PopoverTrigger`.
fn bad_answer_trigger_of(trigger: TriggerRender, is_down: bool) -> Element {
    let TriggerRender {
        id, mut attributes, ..
    } = trigger;
    attributes.retain(is_not_anchor_mark);
    let pressed = is_down.to_string();
    let down_key = is_down.to_string();
    rsx! {
        PopoverTriggerPrimitive {
            id,
            class: action_look(),
            attributes,
            aria_label: "Bad answer",
            aria_pressed: pressed,
            Swap { swap_key: down_key,
                ThumbsDownIcon { class: "size-3.5" }
            }
        }
    }
}

/// Copy, regenerate, switch versions, rate, read aloud and more, under the
/// answer.
#[component]
fn MessageActionBar(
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
) -> Element {
    let mut is_reason_open = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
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
    let regenerate_icon_class = regenerate_icon_class_of(is_regenerating);
    let read_class = read_class_of(is_reading);
    let up_key = is_up.to_string();
    let version_motion = version_motion_of(reduce);
    let versions = use_presence(has_versions, version_motion);
    let press_up = move |()| {
        is_reason_open.set(false);
        if is_up {
            on_feedback.call(None);
            return;
        }
        on_feedback.call(Some(Feedback::Up));
    };
    let change_reason_open = move |(next_open, _reason): (bool, OpenChangeReason)| {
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
    };
    let bad_answer =
        use_callback(move |trigger: TriggerRender| bad_answer_trigger_of(trigger, is_down));
    rsx! {
        MessageActions { class: "-ms-1.5 flex-wrap",
            CopyAction {
                text: copy_text,
                label: "Copy the answer",
                tooltip: "Copy",
                on_copied,
            }
            ActionButton {
                tooltip: regenerate_tooltip,
                label: "Regenerate the answer",
                class: action_look(),
                disabled: is_regenerate_off,
                focusable_when_disabled: true,
                on_press: on_regenerate,
                RefreshCwIcon { class: regenerate_icon_class }
            }
            if versions.is_mounted() {
                span {
                    class: "inline-flex overflow-hidden",
                    style: versions.style(),
                    "data-ndekoui-presence": versions.mark(),
                    onmounted: move |event| versions.on_mounted(event),
                    VersionSwitch {
                        index: version_index,
                        count: version_count,
                        on_previous,
                        on_next,
                    }
                }
            }
            ActionButton {
                tooltip: "Good answer",
                label: "Good answer",
                class: action_look(),
                pressed: is_up,
                on_press: press_up,
                Swap { swap_key: up_key,
                    ThumbsUpIcon { class: "size-3.5" }
                }
            }
            Popover { open: is_reason_open(), on_open_change: change_reason_open,
                Tooltip {
                    TooltipTrigger { render: bad_answer }
                    TooltipContent { "Bad answer" }
                }
                PopoverContent {
                    side: Side::Bottom,
                    align: Align::Start,
                    class: "w-80 max-w-[calc(100vw-2rem)]",
                    ReasonPanel {
                        on_send: on_send_reasons,
                        on_done: move |()| is_reason_open.set(false),
                    }
                }
            }
            ActionButton {
                tooltip: read_label.clone(),
                label: read_label,
                class: read_class,
                on_press: on_toggle_read,
                AnimatedSize {
                    r#as: AnimatedSizeAs::Span,
                    axis: SizeAxis::Width,
                    content_class: "flex items-center justify-center",
                    Swap { swap_key: read_key, {read_glyph_of(is_reading)} }
                }
            }
            DropdownMenu {
                Tooltip {
                    TooltipMenuTrigger { class: action_look(), aria_label: "More actions",
                        EllipsisIcon { class: "size-3.5" }
                    }
                    TooltipContent { "More" }
                }
                DropdownMenuContent { align: Align::End, class: "min-w-48",
                    DropdownMenuItem { onclick: move |_| on_share.call(()),
                        Share2Icon {}
                        "Share"
                    }
                    DropdownMenuItem { onclick: move |_| on_copy_markdown.call(()),
                        CopyIcon {}
                        "Copy as Markdown"
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuItem {
                        variant: DropdownMenuItemVariant::Destructive,
                        onclick: move |_| on_report.call(()),
                        TriangleAlertIcon {}
                        "Report"
                    }
                }
            }
        }
    }
}

/// One version of the answer, which blurs out as the next one blurs in.
#[component]
fn BodyRow(
    version: Version,
    presence: PresenceRow,
    motion: PresenceMotion,
    read_index: Option<usize>,
    is_regenerating: bool,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let tone = body_tone_of(is_regenerating);
    let classes = cn(&[BODY, tone]);
    rsx! {
        p {
            class: classes,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            for (index, sentence) in version.sentences.into_iter().enumerate() {
                span { key: "{index}",
                    {leading_space_of(index)}
                    span { class: sentence_class_of(read_index, index), "{sentence}" }
                }
            }
        }
    }
}

/// An answer with its row of actions: copy, regenerate into up to four
/// versions to page through, rate with reasons, read aloud, share and
/// report.
#[component]
pub fn Answer03() -> Element {
    let state = AnswerState {
        version_count: use_signal(|| 1_usize),
        version_index: use_signal(|| 0_usize),
        is_regenerating: use_signal(|| false),
        feedback: use_signal(|| None::<Feedback>),
        read_state: use_signal(|| ReadState::Idle),
        read_index: use_signal(|| None::<usize>),
        is_reported: use_signal(|| false),
        notice: use_signal(String::new),
        regenerate_timers: use_timeouts(),
        read_timers: use_timeouts(),
    };
    let should_reduce_motion = use_prefers_reduced_motion();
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
    let body_list = use_swap(&version, |current: &Version| current.id.clone());
    let body_rows = body_list.rows();
    let reported = use_presence(is_reported, row_motion);
    rsx! {
        div { class: ROOT,
            div { class: "flex justify-end",
                p { class: BUBBLE, "{QUESTION}" }
            }
            div { class: "flex items-start gap-2.5",
                LabTile { lab: LabId::Anthropic, class: "mt-0.5" }
                div { class: "flex min-w-0 flex-1 flex-col gap-2",
                    p { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                        span { class: "text-foreground font-medium", "Claude" }
                        span { "aria-hidden": "true", "·" }
                        WordRoll { text: version_words }
                    }
                    AnimatedSize {
                        div { class: "relative",
                            for row in body_rows {
                                BodyRow {
                                    key: "{row.key}",
                                    version: row.item,
                                    presence: row.presence,
                                    motion: body_motion,
                                    read_index,
                                    is_regenerating,
                                }
                            }
                        }
                    }
                    MessageActionBar {
                        copy_text,
                        version_index: index,
                        version_count: count,
                        is_regenerating,
                        can_regenerate,
                        feedback: (state.feedback)(),
                        read_state: (state.read_state)(),
                        on_regenerate: move |()| state.regenerate(),
                        on_previous: move |()| state.show_previous(),
                        on_next: move |()| state.show_next(),
                        on_feedback: move |next: Option<Feedback>| state.change_feedback(next),
                        on_send_reasons: move |sent: SentReasons| state.send_reasons(sent),
                        on_toggle_read: move |()| state.toggle_read(),
                        on_share: move |()| state.share(),
                        on_copy_markdown: move |()| state.copy_markdown(),
                        on_report: move |()| state.report(),
                        on_copied: move |()| state.say("Answer copied"),
                    }
                    if reported.is_mounted() {
                        div {
                            class: "overflow-hidden",
                            style: reported.style(),
                            "data-ndekoui-presence": reported.mark(),
                            onmounted: move |event| reported.on_mounted(event),
                            div { class: REPORTED,
                                TriangleAlertIcon { class: "size-3.5 shrink-0" }
                                span { class: "min-w-0 flex-1",
                                    "Reported. Someone will review this answer."
                                }
                                Button {
                                    r#type: "button",
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| state.undo_report(),
                                    class: "h-6 px-2",
                                    RotateCcwIcon { class: "size-3.5" }
                                    "Undo"
                                }
                            }
                        }
                    }
                }
            }
            LiveRegion { message: notice }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

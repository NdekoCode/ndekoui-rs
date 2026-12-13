use leptos::ev::{MouseEvent, PointerEvent};
use leptos::prelude::*;
use leptos::task::spawn_local;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::icons::{
    ChevronLeftIcon, ChevronRightIcon, CopyIcon, EllipsisIcon, RefreshCwIcon, RotateCcwIcon,
    Share2Icon, ThumbsDownIcon, ThumbsUpIcon, TriangleAlertIcon, Volume2Icon,
};
use ndekoui_leptos::motion::{
    EASE_IN_OUT, Length, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_row_presence, use_swap,
};
use ndekoui_leptos::popover::PopoverTrigger as PopoverTriggerPrimitive;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_timeouts::use_timeouts;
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

fn sentence_tone_of(is_read: bool) -> &'static str {
    if is_read {
        return "bg-primary/10";
    }
    "bg-transparent"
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

fn read_glyph_of(is_reading: bool) -> AnyView {
    if is_reading {
        return view! {
            <span class="flex items-center gap-1.5">
                <LevelBars
                    is_active=true
                    count=4
                    seed=1.7
                    class="h-3.5 gap-[2px]"
                    bar_class="w-[2px]"
                />
                <span class="text-xs">"Stop"</span>
            </span>
        }
        .into_any();
    }
    view! { <Volume2Icon class="size-3.5" /> }.into_any()
}

/// Puts `text` on the clipboard, then says `line` once it is there.
fn copy_and_say(text: String, line: &'static str, notice: RwSignal<String>) {
    spawn_local(async move {
        let is_copied = write_text(&text).await;
        if is_copied {
            notice.try_set(line.to_string());
        }
    });
}

/// The reasons and the note a bad answer is sent with.
#[component]
fn ReasonPanel(on_send: Callback<SentReasons>, on_done: Callback<()>) -> impl IntoView {
    let reasons = RwSignal::new(Vec::<&'static str>::new());
    let note = RwSignal::new(String::new());
    let send_state = RwSignal::new(MorphState::Idle);
    let timeouts = use_timeouts();
    let note_id = use_id();
    let label_for = note_id.clone();
    let can_send = Signal::derive(move || {
        let has_reason = reasons.with(|chosen| !chosen.is_empty());
        let has_note = note.with(|text| !text.trim().is_empty());
        has_reason || has_note
    });
    let cannot_send = Signal::derive(move || !can_send.get());
    let send = move |_: MouseEvent| {
        if !can_send.get_untracked() {
            return;
        }
        send_state.set(MorphState::Busy);
        let sent_reasons = reasons.get_untracked();
        let sent_note = note.with_untracked(|text| text.trim().to_string());
        let deliver = move || {
            send_state.set(MorphState::Done);
            on_send.run((sent_reasons, sent_note));
        };
        timeouts.schedule(deliver, SENDING_MS);
        let close_at = SENDING_MS + THANKS_MS;
        timeouts.schedule(move || on_done.run(()), close_at);
    };
    let toggles = {
        FEEDBACK_REASONS
            .into_iter()
            .map(|reason| {
                let is_pressed =
                    Signal::derive(move || reasons.with(|chosen| chosen.contains(&reason)));
                let change = Callback::new(move |is_on: bool| {
                    reasons.update(|chosen| {
                        let next = with_reason(chosen, reason, is_on);
                        *chosen = next;
                    });
                });
                view! {
                    <Toggle
                        variant=ToggleVariant::Outline
                        size=ToggleSize::Sm
                        pressed=is_pressed
                        on_pressed_change=change
                        class="rounded-full text-xs"
                    >
                        {reason}
                    </Toggle>
                }
            })
            .collect_view()
    };
    let hint = move || send_hint_of(can_send.get());
    let change_note = move |text: String| note.set(text);
    view! {
        <div class="flex flex-col gap-3">
            <PopoverTitle>"What went wrong?"</PopoverTitle>
            <div role="group" aria-label="Reasons" class="flex flex-wrap gap-1.5">
                {toggles}
            </div>
            <div class="flex flex-col gap-1.5">
                <label for=label_for class="text-xs font-medium">
                    "Note "
                    <span class="text-muted-foreground font-normal">"(optional)"</span>
                </label>
                <Textarea
                    value=note
                    on_value_change=change_note
                    class="min-h-14"
                    attr:id=note_id
                    attr:placeholder="The fee starts in November, not October"
                />
            </div>
            <div class="flex items-center justify-between gap-3">
                <p class="text-muted-foreground text-xs">{hint}</p>
                <MorphButton
                    r#type="button"
                    size=ButtonSize::Sm
                    state=send_state
                    labels=send_labels()
                    disabled=cannot_send
                    on_click=send
                />
            </div>
        </div>
    }
}

/// An icon action under the answer, with its own tooltip: `MessageAction`
/// takes no press, so each action keeps a tooltip of its own.
#[component]
fn ActionButton(
    #[prop(into)] tooltip: MaybeProp<String>,
    #[prop(into)] label: MaybeProp<String>,
    #[prop(into)] class: Signal<String>,
    #[prop(into, optional)] pressed: MaybeProp<bool>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(optional)] focusable_when_disabled: bool,
    on_press: Callback<()>,
    children: Children,
) -> impl IntoView {
    let is_pressed = move || pressed_text_of(pressed.get());
    let accessible_label = move || label.get();
    let tooltip_text = move || tooltip.get();
    let press = move |_: MouseEvent| on_press.run(());
    view! {
        <Tooltip>
            <TooltipTrigger
                class=class
                button_disabled=disabled
                focusable_when_disabled=focusable_when_disabled
                on_click=press
                attr:aria-label=accessible_label
                attr:aria-pressed=is_pressed
            >
                {children()}
            </TooltipTrigger>
            <TooltipContent>{tooltip_text}</TooltipContent>
        </Tooltip>
    }
}

/// The previous and next buttons around "1 / 2".
#[component]
fn VersionSwitch(
    index: Signal<usize>,
    count: Signal<usize>,
    on_previous: Callback<()>,
    on_next: Callback<()>,
) -> impl IntoView {
    let is_first = Signal::derive(move || index.get() == 0);
    let is_last = Signal::derive(move || {
        let last = count.get().saturating_sub(1);
        index.get() == last
    });
    let position = Signal::derive(move || {
        let number = index.get() + 1;
        number as f64
    });
    let total = Signal::derive(move || count.get() as f64);
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let classes = cn(&[&look, VERSION_BUTTON]);
    view! {
        <span class="text-muted-foreground flex items-center text-xs">
            <ActionButton
                tooltip="Previous version"
                label="Previous version"
                class=classes.clone()
                disabled=is_first
                on_press=on_previous
            >
                <ChevronLeftIcon class="size-3.5" />
            </ActionButton>
            <span class="inline-flex min-w-9 justify-center tabular-nums">
                <MotionNumber value=position />
                <span aria-hidden="true" class="px-0.5">
                    "/"
                </span>
                <span class="sr-only">" of "</span>
                <MotionNumber value=total />
            </span>
            <ActionButton
                tooltip="Next version"
                label="Next version"
                class=classes
                disabled=is_last
                on_press=on_next
            >
                <ChevronRightIcon class="size-3.5" />
            </ActionButton>
        </span>
    }
}

/// The "Bad answer" button: the trigger of its tooltip and of the reasons
/// popover at once, as React's `MessageAction` around a `PopoverTrigger`.
/// The space before the sentence at `index`, as a text only when there is
/// one: Leptos writes an empty text as a space on the server.
fn space_before(index: usize) -> Option<&'static str> {
    let space = leading_space_of(index);
    if space.is_empty() {
        return None;
    }
    Some(space)
}

fn bad_answer_trigger_of(trigger: TriggerRender, is_down: Signal<bool>) -> AnyView {
    let TriggerRender {
        id,
        on_click,
        on_pointer_down,
        trigger_attribute,
        disabled_attribute,
        ..
    } = trigger;
    let click = move |event: MouseEvent| on_click.run(event);
    let pointer_down = move |event: PointerEvent| on_pointer_down.run(event);
    let pressed = move || is_down.get().to_string();
    let down_key = Signal::derive(move || is_down.get().to_string());
    view! {
        <PopoverTriggerPrimitive
            id=id
            class=action_look()
            on:click=click
            on:pointerdown=pointer_down
            attr:data-slot="tooltip-trigger"
            attr:aria-label="Bad answer"
            attr:aria-pressed=pressed
            attr:data-base-ui-tooltip-trigger=trigger_attribute
            attr:data-trigger-disabled=disabled_attribute
        >
            <Swap swap_key=down_key>
                <ThumbsDownIcon class="size-3.5" />
            </Swap>
        </PopoverTriggerPrimitive>
    }
    .into_any()
}

/// Copy, regenerate, switch versions, rate, read aloud and more, under the
/// answer.
#[component]
fn MessageActionBar(
    copy_text: Signal<String>,
    version_index: Signal<usize>,
    version_count: Signal<usize>,
    is_regenerating: Signal<bool>,
    can_regenerate: Signal<bool>,
    feedback: Signal<Option<Feedback>>,
    read_state: Signal<ReadState>,
    on_regenerate: Callback<()>,
    on_previous: Callback<()>,
    on_next: Callback<()>,
    on_feedback: Callback<Option<Feedback>>,
    on_send_reasons: Callback<SentReasons>,
    on_toggle_read: Callback<()>,
    on_share: Callback<()>,
    on_copy_markdown: Callback<()>,
    on_report: Callback<()>,
    on_copied: Callback<()>,
) -> impl IntoView {
    let is_reason_open = RwSignal::new(false);
    let reduce = use_prefers_reduced_motion();
    let is_up = Signal::derive(move || feedback.get() == Some(Feedback::Up));
    let is_down = Signal::derive(move || feedback.get() == Some(Feedback::Down));
    let is_reading = Signal::derive(move || read_state.get() == ReadState::Reading);
    let has_versions = Signal::derive(move || version_count.get() > 1);
    let is_regenerate_off = Signal::derive(move || {
        let is_full = !can_regenerate.get();
        is_full || is_regenerating.get()
    });
    let read_label = Signal::derive(move || read_label_of(read_state.get()));
    let read_key = Signal::derive(move || read_key_of(read_state.get()));
    let regenerate_tooltip = Signal::derive(move || regenerate_tooltip_of(can_regenerate.get()));
    let regenerate_icon_class =
        Signal::derive(move || regenerate_icon_class_of(is_regenerating.get()));
    let read_class = Signal::derive(move || read_class_of(is_reading.get()));
    let up_key = Signal::derive(move || is_up.get().to_string());
    let version_motion = Signal::derive(move || version_motion_of(reduce.get()));
    let versions = use_presence(has_versions, version_motion);
    let reason_open: Signal<bool> = is_reason_open.into();
    let press_up = Callback::new(move |()| {
        is_reason_open.set(false);
        if is_up.get_untracked() {
            on_feedback.run(None);
            return;
        }
        on_feedback.run(Some(Feedback::Up));
    });
    let change_reason_open =
        Callback::new(move |(next_open, _reason): (bool, OpenChangeReason)| {
            if !next_open {
                is_reason_open.set(false);
                return;
            }
            if is_down.get_untracked() {
                on_feedback.run(None);
                return;
            }
            on_feedback.run(Some(Feedback::Down));
            is_reason_open.set(true);
        });
    let close_reasons = Callback::new(move |()| is_reason_open.set(false));
    let bad_answer =
        Callback::new(move |trigger: TriggerRender| bad_answer_trigger_of(trigger, is_down));
    let share = move |_: MouseEvent| on_share.run(());
    let copy_markdown = move |_: MouseEvent| on_copy_markdown.run(());
    let report = move |_: MouseEvent| on_report.run(());
    let read_glyph = move || read_glyph_of(is_reading.get());
    view! {
        <MessageActions class="-ms-1.5 flex-wrap">
            <CopyAction text=copy_text label="Copy the answer" tooltip="Copy" on_copied=on_copied />
            <ActionButton
                tooltip=regenerate_tooltip
                label="Regenerate the answer"
                class=action_look()
                disabled=is_regenerate_off
                focusable_when_disabled=true
                on_press=on_regenerate
            >
                <RefreshCwIcon class=regenerate_icon_class />
            </ActionButton>
            <Show when=move || versions.is_mounted()>
                <span
                    class="inline-flex overflow-hidden"
                    style=move || versions.style()
                    node_ref=versions.node()
                >
                    <VersionSwitch
                        index=version_index
                        count=version_count
                        on_previous=on_previous
                        on_next=on_next
                    />
                </span>
            </Show>
            <ActionButton
                tooltip="Good answer"
                label="Good answer"
                class=action_look()
                pressed=is_up
                on_press=press_up
            >
                <Swap swap_key=up_key>
                    <ThumbsUpIcon class="size-3.5" />
                </Swap>
            </ActionButton>
            <Popover open=reason_open on_open_change=change_reason_open>
                <Tooltip>
                    <TooltipTrigger render=bad_answer>""</TooltipTrigger>
                    <TooltipContent>"Bad answer"</TooltipContent>
                </Tooltip>
                <PopoverContent
                    side=Side::Bottom
                    align=Align::Start
                    class="w-80 max-w-[calc(100vw-2rem)]"
                >
                    <ReasonPanel on_send=on_send_reasons on_done=close_reasons />
                </PopoverContent>
            </Popover>
            <ActionButton
                tooltip=read_label
                label=read_label
                class=read_class
                on_press=on_toggle_read
            >
                <AnimatedSize
                    r#as=AnimatedSizeAs::Span
                    axis=SizeAxis::Width
                    content_class="flex items-center justify-center"
                >
                    <Swap swap_key=read_key>{read_glyph}</Swap>
                </AnimatedSize>
            </ActionButton>
            <DropdownMenu>
                <Tooltip>
                    <TooltipMenuTrigger class=action_look() attr:aria-label="More actions">
                        <EllipsisIcon class="size-3.5" />
                    </TooltipMenuTrigger>
                    <TooltipContent>"More"</TooltipContent>
                </Tooltip>
                <DropdownMenuContent align=Align::End class="min-w-48">
                    <DropdownMenuItem on_click=share>
                        <Share2Icon />
                        "Share"
                    </DropdownMenuItem>
                    <DropdownMenuItem on_click=copy_markdown>
                        <CopyIcon />
                        "Copy as Markdown"
                    </DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem variant=DropdownMenuItemVariant::Destructive on_click=report>
                        <TriangleAlertIcon />
                        "Report"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </MessageActions>
    }
}

/// One version of the answer, which blurs out as the next one blurs in.
#[component]
fn BodyRow(
    version: Version,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    read_index: Signal<Option<usize>>,
    is_regenerating: Signal<bool>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let classes = move || {
        let tone = body_tone_of(is_regenerating.get());
        cn(&[BODY, tone])
    };
    let sentences = version
        .sentences
        .into_iter()
        .enumerate()
        .map(|(index, sentence)| {
            let tone = move || {
                let is_read = read_index.get() == Some(index);
                let shade = sentence_tone_of(is_read);
                cn(&[SENTENCE, shade])
            };
            view! {
                <span>
                    {space_before(index)}
                    <span class=tone>{sentence}</span>
                </span>
            }
        })
        .collect_view();
    view! {
        <p class=classes style=move || presence.style() node_ref=presence.node()>
            {sentences}
        </p>
    }
}

/// An answer with its row of actions: copy, regenerate into up to four
/// versions to page through, rate with reasons, read aloud, share and
/// report.
#[component]
pub fn Answer03() -> impl IntoView {
    let version_count = RwSignal::new(1_usize);
    let version_index = RwSignal::new(0_usize);
    let is_regenerating = RwSignal::new(false);
    let feedback = RwSignal::new(None::<Feedback>);
    let read_state = RwSignal::new(ReadState::Idle);
    let read_index = RwSignal::new(None::<usize>);
    let is_reported = RwSignal::new(false);
    let notice = RwSignal::new(String::new());
    let regenerate_timers = use_timeouts();
    let read_timers = use_timeouts();
    let reduce = use_prefers_reduced_motion();
    let body_motion = Signal::derive(move || body_motion_of(reduce.get()));
    let row_motion = Signal::derive(move || row_presence_of(reduce.get()));
    let version = Signal::derive(move || version_of(version_index.get()));
    let can_regenerate = Signal::derive(move || version_count.get() < MAX_VERSIONS);
    let version_words =
        Signal::derive(move || version_line_of(version_index.get(), version_count.get()));
    let copy_text = Signal::derive(move || version.with(text_of));
    let body_rows = use_swap(version, |current: &Version| current.id.clone());
    let reported = use_presence(is_reported, row_motion);

    let stop_reading = move || {
        read_timers.clear_all();
        read_state.set(ReadState::Idle);
        read_index.set(None);
    };
    let start_reading = move || {
        let current = version.get_untracked();
        let (starts, total) = read_times_of(&current.sentences);
        read_state.set(ReadState::Reading);
        read_index.set(Some(0));
        notice.set("Reading the answer aloud".to_string());
        for (index, start) in starts.into_iter().enumerate() {
            read_timers.schedule(move || read_index.set(Some(index)), start);
        }
        let finish = move || {
            read_state.set(ReadState::Idle);
            read_index.set(None);
            notice.set("Finished reading".to_string());
        };
        read_timers.schedule(finish, total);
    };
    let toggle_read = Callback::new(move |()| {
        if read_state.get_untracked() == ReadState::Reading {
            stop_reading();
            notice.set("Stopped reading".to_string());
            return;
        }
        start_reading();
    });
    let regenerate = Callback::new(move |()| {
        let is_full = !can_regenerate.get_untracked();
        let is_busy = is_regenerating.get_untracked();
        if is_full || is_busy {
            return;
        }
        stop_reading();
        is_regenerating.set(true);
        notice.set("Writing a new version".to_string());
        let next_index = version_count.get_untracked();
        let next_count = next_index + 1;
        let land = move || {
            version_count.set(next_count);
            version_index.set(next_index);
            is_regenerating.set(false);
            notice.set(version_line_of(next_index, next_count));
        };
        regenerate_timers.schedule(land, REGENERATE_MS);
    });
    let show_version = move |index: usize| {
        stop_reading();
        version_index.set(index);
        let count = version_count.get_untracked();
        notice.set(version_line_of(index, count));
    };
    let show_previous = Callback::new(move |()| {
        let current = version_index.get_untracked();
        let previous = current.saturating_sub(1);
        show_version(previous);
    });
    let show_next = Callback::new(move |()| {
        let next = version_index.get_untracked() + 1;
        show_version(next);
    });
    let change_feedback = Callback::new(move |next: Option<Feedback>| {
        feedback.set(next);
        notice.set(feedback_line_of(next));
    });
    let send_reasons = Callback::new(move |(reasons, note): SentReasons| {
        let has_note = !note.is_empty();
        if has_note {
            notice.set("Thanks, your note was sent".to_string());
            return;
        }
        let sent = count_of(reasons.len(), "reason", None);
        notice.set(format!("Thanks, {sent} sent"));
    });
    let share = Callback::new(move |()| {
        copy_and_say(SHARE_LINK.to_string(), "Share link copied", notice);
    });
    let copy_markdown = Callback::new(move |()| {
        let markdown = version.with_untracked(markdown_of);
        copy_and_say(markdown, "Copied as Markdown", notice);
    });
    let report = Callback::new(move |()| {
        is_reported.set(true);
        notice.set("Answer reported".to_string());
    });
    let undo_report = move |_: MouseEvent| {
        is_reported.set(false);
        notice.set("Report withdrawn".to_string());
    };
    let copied = Callback::new(move |()| notice.set("Answer copied".to_string()));

    view! {
        <div class=ROOT>
            <div class="flex justify-end">
                <p class=BUBBLE>{QUESTION}</p>
            </div>
            <div class="flex items-start gap-2.5">
                <LabTile lab=LabId::Anthropic class="mt-0.5" />
                <div class="flex min-w-0 flex-1 flex-col gap-2">
                    <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
                        <span class="text-foreground font-medium">"Claude"</span>
                        <span aria-hidden="true">"·"</span>
                        <WordRoll text=version_words />
                    </p>
                    <AnimatedSize>
                        <div class="relative">
                            <For each=move || body_rows.rows() key=|row| row.key.clone() let:row>
                                <BodyRow
                                    version=row.item
                                    presence=row.presence
                                    motion=body_motion
                                    read_index=read_index.into()
                                    is_regenerating=is_regenerating.into()
                                />
                            </For>
                        </div>
                    </AnimatedSize>
                    <MessageActionBar
                        copy_text=copy_text
                        version_index=version_index.into()
                        version_count=version_count.into()
                        is_regenerating=is_regenerating.into()
                        can_regenerate=can_regenerate
                        feedback=feedback.into()
                        read_state=read_state.into()
                        on_regenerate=regenerate
                        on_previous=show_previous
                        on_next=show_next
                        on_feedback=change_feedback
                        on_send_reasons=send_reasons
                        on_toggle_read=toggle_read
                        on_share=share
                        on_copy_markdown=copy_markdown
                        on_report=report
                        on_copied=copied
                    />
                    <Show when=move || reported.is_mounted()>
                        <div
                            class="overflow-hidden"
                            style=move || reported.style()
                            node_ref=reported.node()
                        >
                            <div class=REPORTED>
                                <TriangleAlertIcon class="size-3.5 shrink-0" />
                                <span class="min-w-0 flex-1">
                                    "Reported. Someone will review this answer."
                                </span>
                                <Button
                                    r#type="button"
                                    variant=ButtonVariant::Ghost
                                    size=ButtonSize::Sm
                                    on_click=undo_report
                                    class="h-6 px-2"
                                >
                                    <RotateCcwIcon class="size-3.5" />
                                    "Undo"
                                </Button>
                            </div>
                        </div>
                    </Show>
                </div>
            </div>
            <LiveRegion message=notice />
        </div>
    }
}

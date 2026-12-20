use std::borrow::Cow;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ImageIcon, PaperclipIcon, SendIcon, XIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence, use_travel_group,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::status_orb::{StatusOrb, StatusOrbTone};
use crate::components::textarea::Textarea;

use self::parts::action_button::{ActionButton, ActionLabels, ActionState, use_timed_action};
use self::parts::choice_segments::{ChoiceSegments, SegmentGlyph, SegmentOption};
use self::parts::modal_frame::{
    ModalCloseButton, ModalDescription, ModalFooter, ModalHeader, ModalPreview, ModalSize,
    ModalTitle,
};
use self::parts::motion::{SwapKind, TravelMark, chip_variants_of, morph_of};
use self::parts::people::{CURRENT_USER, WORKSPACE_NAME, first_name_of};
use self::parts::swap::Swap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FeedbackKind {
    Idea,
    Problem,
    Praise,
}

impl FeedbackKind {
    fn value(self) -> &'static str {
        match self {
            Self::Idea => "idea",
            Self::Problem => "problem",
            Self::Praise => "praise",
        }
    }

    fn placeholder(self) -> &'static str {
        match self {
            Self::Idea => "Describe the idea and the problem it would solve",
            Self::Problem => "What you did, what happened and what you expected",
            Self::Praise => "What worked well, and where",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Attachment {
    name: String,
    size: String,
}

/// What the attach slot shows: the attached file, or the empty slot.
#[derive(Clone, Debug, PartialEq, Eq)]
enum SlotView {
    File(Attachment),
    Empty,
}

/// The step on show: the form (a new one after each sending), or the thanks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Form(u32),
    Thanks,
}

const KINDS: [SegmentOption; 3] = [
    SegmentOption {
        value: "idea",
        label: "Idea",
        icon: Some(SegmentGlyph::Lightbulb),
    },
    SegmentOption {
        value: "problem",
        label: "Problem",
        icon: Some(SegmentGlyph::TriangleAlert),
    },
    SegmentOption {
        value: "praise",
        label: "Praise",
        icon: Some(SegmentGlyph::ThumbsUp),
    },
];

const SCALE: [u8; 5] = [1, 2, 3, 4, 5];

const FIRST_RATING: u8 = 4;

const MESSAGE_LIMIT: usize = 500;

const KILOBYTE: f64 = 1024.0;

const MEGABYTE: f64 = KILOBYTE * KILOBYTE;

const SEND_LABELS: ActionLabels = ActionLabels {
    idle: Cow::Borrowed("Send feedback"),
    working: Cow::Borrowed("Sending"),
    done: Cow::Borrowed("Sent"),
};

const STEP_TRANSITION: Transition = Transition::tween(0.2, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const STEP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const STEP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: STEP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: STEP_HIDDEN,
    transition: STEP_TRANSITION,
    delay: 0.0,
    exit_transition: STEP_TRANSITION,
    exit_delay: 0.0,
};

const STEP_FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const STEP_FADE: PresenceMotion = PresenceMotion {
    initial: STEP_FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: STEP_FADE_HIDDEN,
    transition: STEP_TRANSITION,
    delay: 0.0,
    exit_transition: STEP_TRANSITION,
    exit_delay: 0.0,
};

const SCALE_SEGMENT: &str = concat!(
    "relative isolate flex h-7 flex-1 cursor-pointer items-center justify-center rounded-full text-[13px] font-medium tabular-nums text-muted-foreground",
    " transition-colors duration-150 hover:text-foreground has-data-checked:text-foreground",
    " has-focus-visible:ring-[3px] has-focus-visible:ring-ring/25",
);

const SCALE_THUMB: &str = "absolute inset-0 -z-10 rounded-full bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

const SCALE_TRACK: &str = "bg-foreground/[0.05] flex flex-1 gap-0.5 rounded-full p-0.5";

const ATTACHED: &str = "bg-card hairline-ring ring-border flex h-11 items-center gap-2.5 rounded-lg pr-1.5 pl-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const SLOT: &str = "hairline-border border-foreground/20 text-muted-foreground hover:bg-foreground/[0.02] hover:text-foreground has-focus-visible:ring-ring/25 flex h-11 cursor-pointer items-center justify-center gap-2 rounded-lg border-dashed text-[13px] transition-colors duration-150 has-focus-visible:ring-[3px]";

fn kind_of(value: &str) -> Option<FeedbackKind> {
    match value {
        "idea" => Some(FeedbackKind::Idea),
        "problem" => Some(FeedbackKind::Problem),
        "praise" => Some(FeedbackKind::Praise),
        _ => None,
    }
}

fn thanks_line_of(kind: FeedbackKind) -> String {
    match kind {
        FeedbackKind::Idea => {
            "The product team reads every idea and links it to the roadmap once it is planned"
                .to_string()
        }
        FeedbackKind::Problem => format!(
            "We reply by e-mail within two working days, at {}",
            CURRENT_USER.email
        ),
        FeedbackKind::Praise => "It goes straight to the people who built that part".to_string(),
    }
}

fn first_attachment() -> Attachment {
    Attachment {
        name: "timesheet-export.png".to_string(),
        size: "284 KB".to_string(),
    }
}

fn step_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return STEP_FADE;
    }
    STEP_VARIANTS
}

fn question_of(rating: u8) -> &'static str {
    if rating <= 2 {
        return "What got in your way";
    }
    if rating == 3 {
        return "What would make it work better for you";
    }
    "What do you rely on most"
}

/// `bytes` in kilobytes below a megabyte, else in megabytes to a tenth,
/// rounded as `toFixed(1)` rounds.
fn size_label_of(bytes: f64) -> String {
    if bytes < MEGABYTE {
        let exact = bytes / KILOBYTE;
        let rounded = exact.round();
        let kilobytes = rounded.max(1.0);
        return format!("{kilobytes} KB");
    }
    let scaled = bytes * 10.0 / MEGABYTE;
    let tenths = scaled.round() as u64;
    let whole = tenths / 10;
    let tenth = tenths % 10;
    format!("{whole}.{tenth} MB")
}

/// The rating `value` names, if it is on the scale.
fn rating_of(value: &str) -> Option<u8> {
    let parsed = value.parse::<u8>().ok();
    parsed.filter(|rating| SCALE.contains(rating))
}

/// The length JavaScript gives a string: its UTF-16 units.
fn count_line_of(message: &str) -> String {
    let length = message.encode_utf16().count();
    format!("{length} of {MESSAGE_LIMIT} characters")
}

fn has_text(message: &str) -> bool {
    let trimmed = message.trim();
    !trimmed.is_empty()
}

fn slot_of(attachment: Option<Attachment>) -> SlotView {
    let Some(attachment) = attachment else {
        return SlotView::Empty;
    };
    SlotView::File(attachment)
}

fn slot_key_of(slot: &SlotView) -> &'static str {
    match slot {
        SlotView::File(_) => "file",
        SlotView::Empty => "slot",
    }
}

fn step_of(is_sent: bool, form_key: u32) -> Step {
    if is_sent {
        return Step::Thanks;
    }
    Step::Form(form_key)
}

fn step_key_of(step: &Step) -> String {
    match step {
        Step::Form(form_key) => format!("form-{form_key}"),
        Step::Thanks => "thanks".to_string(),
    }
}

fn description_line() -> String {
    format!("It goes to the people who build {WORKSPACE_NAME}; they read every message")
}

fn scale_line() -> String {
    format!("How well does {WORKSPACE_NAME} work for you")
}

fn remove_label_of(name: &str) -> String {
    format!("Remove {name}")
}

/// Empties the file input `id` names, so the same file can be picked again.
fn empty_input(id: &str) {
    let script = format!("document.getElementById({id:?}).value = ''");
    document::eval(&script);
}

#[component]
fn RatingScale(rating: u8, label_id: String, on_change: EventHandler<u8>) -> Element {
    let travel = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = morph_of(should_reduce_motion());
    let change_rating = move |value: String| {
        let next_rating = rating_of(&value);
        if let Some(next_rating) = next_rating {
            on_change.call(next_rating);
        }
    };
    rsx! {
        div { class: "flex items-center gap-3",
            span { class: "text-muted-foreground shrink-0 text-xs", "Not well" }
            RadioGroup {
                aria_labelledby: "{label_id}",
                value: rating.to_string(),
                on_value_change: change_rating,
                class: SCALE_TRACK,
                for step in SCALE {
                    label { key: "{step}", class: SCALE_SEGMENT,
                        RadioGroupItem { value: step.to_string(), class: "sr-only" }
                        if step == rating {
                            TravelMark {
                                travel,
                                transition,
                                class: SCALE_THUMB,
                            }
                        }
                        "{step}"
                    }
                }
            }
            span { class: "text-muted-foreground shrink-0 text-xs", "Very well" }
        }
    }
}

#[component]
fn AttachedFile(
    attachment: Attachment,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<()>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let remove_label = remove_label_of(&attachment.name);
    rsx! {
        div {
            class: ATTACHED,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            span { class: "keycap-3d text-muted-foreground flex size-7 shrink-0 items-center justify-center rounded-md",
                ImageIcon { class: "size-3.5" }
            }
            span { class: "flex min-w-0 flex-1 flex-col",
                span { class: "truncate text-[13px] font-medium", "{attachment.name}" }
                span { class: "text-muted-foreground text-xs tabular-nums", "{attachment.size}" }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: remove_label,
                onclick: move |_| on_remove.call(()),
                class: "text-muted-foreground",
                XIcon {}
            }
        }
    }
}

#[component]
fn EmptySlot(
    input_id: String,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_attach: EventHandler<Attachment>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let picked_from = input_id.clone();
    let pick_file = move |event: FormEvent| {
        let files = event.files();
        empty_input(&picked_from);
        let Some(file) = files.first() else {
            return;
        };
        let bytes = file.size() as f64;
        let size = size_label_of(bytes);
        let attachment = Attachment {
            name: file.name(),
            size,
        };
        on_attach.call(attachment);
    };
    rsx! {
        label {
            r#for: "{input_id}",
            class: SLOT,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            PaperclipIcon { class: "size-4" }
            "Attach a screenshot"
            span { class: "text-muted-foreground/80", "(optional)" }
            input {
                id: "{input_id}",
                r#type: "file",
                accept: "image/png,image/jpeg",
                onchange: pick_file,
                class: "sr-only",
            }
        }
    }
}

fn slot_row_of(
    slot: SlotView,
    key: &'static str,
    presence: PresenceRow,
    input_id: String,
    motion: PresenceMotion,
    on_attach: EventHandler<Attachment>,
    on_remove: EventHandler<()>,
) -> Element {
    match slot {
        SlotView::File(attachment) => rsx! {
            AttachedFile {
                key: "{key}",
                attachment,
                presence,
                motion,
                on_remove,
            }
        },
        SlotView::Empty => rsx! {
            EmptySlot {
                key: "{key}",
                input_id,
                presence,
                motion,
                on_attach,
            }
        },
    }
}

#[component]
fn AttachSlot(
    attachment: Option<Attachment>,
    on_attach: EventHandler<Attachment>,
    on_remove: EventHandler<()>,
) -> Element {
    let input_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = chip_variants_of(should_reduce_motion());
    let slots = vec![slot_of(attachment)];
    let list = use_presence_list(&slots, slot_key_of, PresenceMode::PopLayout);
    let rows = list.rows();
    rsx! {
        div { class: "relative h-11",
            for row in rows {
                {
                    slot_row_of(
                        row.item,
                        row.key,
                        row.presence,
                        input_id.clone(),
                        variants,
                        on_attach,
                        on_remove,
                    )
                }
            }
        }
    }
}

#[component]
fn FeedbackForm(
    kind: FeedbackKind,
    on_kind_change: EventHandler<FeedbackKind>,
    on_sent: EventHandler<()>,
) -> Element {
    let mut rating = use_signal(|| FIRST_RATING);
    let mut message = use_signal(String::new);
    let mut attachment = use_signal(|| Some(first_attachment()));
    let action = use_timed_action();
    let scale_label_id = use_id();
    let message_id = use_id();
    let count_id = use_id();
    let question = question_of(rating());
    let text = message();
    let has_message = has_text(&text);
    let is_idle = action.state() == ActionState::Idle;
    let is_send_disabled = is_idle && !has_message;
    let count_line = count_line_of(&text);
    let change_kind = move |value: &'static str| {
        let next_kind = kind_of(value);
        if let Some(next_kind) = next_kind {
            on_kind_change.call(next_kind);
        }
    };
    let send = move |event: FormEvent| {
        event.prevent_default();
        if !has_message {
            return;
        }
        action.run(move || on_sent.call(()));
    };
    rsx! {
        form { onsubmit: send, class: "flex flex-col gap-5",
            ModalHeader {
                ModalTitle { "Send feedback" }
                ModalDescription { "{description_line()}" }
            }
            ChoiceSegments {
                label: "Kind of feedback",
                value: kind.value(),
                options: KINDS,
                on_value_change: change_kind,
            }
            div { class: "flex flex-col gap-2",
                span { id: "{scale_label_id}", class: "text-[13px] font-medium", "{scale_line()}" }
                RatingScale {
                    rating: rating(),
                    label_id: scale_label_id.clone(),
                    on_change: move |next_rating: u8| rating.set(next_rating),
                }
            }
            div { class: "flex flex-col gap-1.5",
                div { class: "flex items-baseline justify-between gap-3",
                    label {
                        r#for: "{message_id}",
                        class: "text-[13px] font-medium",
                        Swap {
                            swap_key: question.to_string(),
                            kind: SwapKind::Label,
                            "{question}"
                        }
                    }
                    span { class: "text-muted-foreground text-xs", "Required" }
                }
                Textarea {
                    id: "{message_id}",
                    required: true,
                    maxlength: MESSAGE_LIMIT.to_string(),
                    aria_describedby: "{count_id}",
                    placeholder: kind.placeholder(),
                    value: text.clone(),
                    on_value_change: move |next_text: String| message.set(next_text),
                    class: "min-h-24",
                }
                p {
                    id: "{count_id}",
                    class: "text-muted-foreground self-end text-xs tabular-nums",
                    "{count_line}"
                }
            }
            AttachSlot {
                attachment: attachment(),
                on_attach: move |picked: Attachment| attachment.set(Some(picked)),
                on_remove: move |_| attachment.set(None),
            }
            ModalFooter {
                ModalCloseButton { r#type: "button", variant: ButtonVariant::Ghost, "Cancel" }
                ActionButton {
                    r#type: "submit",
                    state: action.state(),
                    idle_icon: rsx! {
                        SendIcon {}
                    },
                    labels: SEND_LABELS,
                    disabled: is_send_disabled,
                }
            }
        }
    }
}

#[component]
fn ThanksStep(kind: FeedbackKind, on_send_more: EventHandler<()>) -> Element {
    let first_name = first_name_of(&CURRENT_USER);
    let thanks_line = thanks_line_of(kind);
    rsx! {
        div { class: "flex flex-col gap-5",
            ModalHeader { class: "items-start gap-3",
                StatusOrb { tone: StatusOrbTone::Success }
                ModalTitle { "Thanks, {first_name}" }
                ModalDescription { "{thanks_line}" }
            }
            ModalFooter {
                Button {
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| on_send_more.call(()),
                    "Send more feedback"
                }
                ModalCloseButton { variant: ButtonVariant::Outline, "Close" }
            }
        }
    }
}

#[component]
fn StepRow(
    step: Step,
    presence: PresenceRow,
    motion: PresenceMotion,
    kind: FeedbackKind,
    on_kind_change: EventHandler<FeedbackKind>,
    on_sent: EventHandler<()>,
    on_send_more: EventHandler<()>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let content = match step {
        Step::Form(_) => rsx! {
            FeedbackForm { kind, on_kind_change, on_sent }
        },
        Step::Thanks => rsx! {
            ThanksStep { kind, on_send_more }
        },
    };
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content}
        }
    }
}

#[component]
fn FeedbackContent() -> Element {
    let mut kind = use_signal(|| FeedbackKind::Idea);
    let mut is_sent = use_signal(|| false);
    let mut form_key = use_signal(|| 0_u32);
    let should_reduce_motion = use_prefers_reduced_motion();
    let step_variants = step_variants_of(should_reduce_motion());
    let steps = vec![step_of(is_sent(), form_key())];
    let list = use_presence_list(&steps, step_key_of, PresenceMode::PopLayout);
    let rows = list.rows();
    let send_more = move |_| {
        *form_key.write() += 1;
        is_sent.set(false);
    };
    rsx! {
        div { class: "relative",
            for row in rows {
                StepRow {
                    key: "{row.key}",
                    step: row.item,
                    presence: row.presence,
                    motion: step_variants,
                    kind: kind(),
                    on_kind_change: move |next_kind: FeedbackKind| kind.set(next_kind),
                    on_sent: move |_| is_sent.set(true),
                    on_send_more: send_more,
                }
            }
        }
    }
}

fn feedback(_: ()) -> Element {
    rsx! {
        FeedbackContent {}
    }
}

/// Feedback in two steps: a kind, a rating, a message and a screenshot, then
/// a thanks that says who reads it.
#[component]
pub fn Modal09() -> Element {
    rsx! {
        ModalPreview {
            trigger_label: "Open send feedback",
            size: ModalSize::Md,
            content: feedback,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

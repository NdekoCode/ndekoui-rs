use std::borrow::Cow;

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ImageIcon, PaperclipIcon, SendIcon, XIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, TravelGroup,
    use_presence_list, use_row_presence, use_travel_group,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};
use crate::components::ui::textarea::Textarea;

use super::parts::action_button::{ActionButton, ActionLabels, ActionState, use_timed_action};
use super::parts::choice_segments::{ChoiceSegments, SegmentGlyph, SegmentOption};
use super::parts::modal_frame::{
    ModalCloseButton, ModalDescription, ModalFooter, ModalHeader, ModalPreview, ModalSize,
    ModalTitle,
};
use super::parts::motion::{SwapKind, TravelMark, chip_variants_of, morph_of};
use super::parts::people::{CURRENT_USER, WORKSPACE_NAME, first_name_of};
use super::parts::swap::Swap;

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

#[component]
fn ScaleStep(step: u8, #[prop(into)] rating: Signal<u8>, travel: TravelGroup) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || morph_of(should_reduce_motion.get()));
    let is_picked = move || rating.get() == step;
    view! {
        <label class=SCALE_SEGMENT>
            <RadioGroupItem value=step.to_string() class="sr-only" />
            <Show when=is_picked>
                <TravelMark travel=travel transition=transition class=SCALE_THUMB />
            </Show>
            {step}
        </label>
    }
}

#[component]
fn RatingScale(
    #[prop(into)] rating: Signal<u8>,
    label_id: String,
    on_change: Callback<u8>,
) -> impl IntoView {
    let travel = use_travel_group();
    let rating_value = Signal::derive(move || rating.get().to_string());
    let change_rating = move |value: String| {
        let next_rating = rating_of(&value);
        if let Some(next_rating) = next_rating {
            on_change.run(next_rating);
        }
    };
    view! {
        <div class="flex items-center gap-3">
            <span class="text-muted-foreground shrink-0 text-xs">"Not well"</span>
            <RadioGroup
                attr:aria-labelledby=label_id
                value=rating_value
                on_value_change=change_rating
                class=SCALE_TRACK
            >
                <For each=move || SCALE key=|step| *step let:step>
                    <ScaleStep step=step rating=rating travel=travel />
                </For>
            </RadioGroup>
            <span class="text-muted-foreground shrink-0 text-xs">"Very well"</span>
        </div>
    }
}

#[component]
fn AttachedFile(
    attachment: Attachment,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_remove: Callback<()>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let remove_label = remove_label_of(&attachment.name);
    let remove = Callback::new(move |_: ev::MouseEvent| on_remove.run(()));
    view! {
        <div class=ATTACHED style=move || presence.style() node_ref=presence.node()>
            <span class="keycap-3d text-muted-foreground flex size-7 shrink-0 items-center justify-center rounded-md">
                <ImageIcon class="size-3.5" />
            </span>
            <span class="flex min-w-0 flex-1 flex-col">
                <span class="truncate text-[13px] font-medium">{attachment.name}</span>
                <span class="text-muted-foreground text-xs tabular-nums">{attachment.size}</span>
            </span>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=remove_label
                on_click=remove
                class="text-muted-foreground"
            >
                <XIcon />
            </Button>
        </div>
    }
}

#[component]
fn EmptySlot(
    input_id: String,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_attach: Callback<Attachment>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let input_ref = NodeRef::<html::Input>::new();
    let label_for = input_id.clone();
    let pick_file = move |_: ev::Event| {
        let Some(input) = input_ref.get_untracked() else {
            return;
        };
        let files = input.files();
        let file = files.and_then(|list| list.get(0));
        input.set_value("");
        let Some(file) = file else {
            return;
        };
        let size = size_label_of(file.size());
        let attachment = Attachment {
            name: file.name(),
            size,
        };
        on_attach.run(attachment);
    };
    view! {
        <label for=label_for class=SLOT style=move || presence.style() node_ref=presence.node()>
            <PaperclipIcon class="size-4" />
            "Attach a screenshot"
            <span class="text-muted-foreground/80">"(optional)"</span>
            <input
                node_ref=input_ref
                id=input_id
                type="file"
                accept="image/png,image/jpeg"
                on:change=pick_file
                class="sr-only"
            />
        </label>
    }
}

#[component]
fn AttachSlot(
    #[prop(into)] attachment: Signal<Option<Attachment>>,
    on_attach: Callback<Attachment>,
    on_remove: Callback<()>,
) -> impl IntoView {
    let input_id = StoredValue::new(use_id());
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || chip_variants_of(should_reduce_motion.get()));
    let slots = Signal::derive(move || vec![slot_of(attachment.get())]);
    let list = use_presence_list(slots, slot_key_of, PresenceMode::PopLayout);
    let row_of = move |slot: SlotView, presence: PresenceRow| match slot {
        SlotView::File(attachment) => view! {
            <AttachedFile
                attachment=attachment
                presence=presence
                motion=variants
                on_remove=on_remove
            />
        }
        .into_any(),
        SlotView::Empty => view! {
            <EmptySlot
                input_id=input_id.get_value()
                presence=presence
                motion=variants
                on_attach=on_attach
            />
        }
        .into_any(),
    };
    view! {
        <div class="relative h-11">
            <For each=move || list.rows() key=|row| row.key let:row>
                {row_of(row.item, row.presence)}
            </For>
        </div>
    }
}

#[component]
fn FeedbackForm(
    #[prop(into)] kind: Signal<FeedbackKind>,
    on_kind_change: Callback<FeedbackKind>,
    on_sent: Callback<()>,
) -> impl IntoView {
    let rating = RwSignal::new(FIRST_RATING);
    let message = RwSignal::new(String::new());
    let attachment = RwSignal::new(Some(first_attachment()));
    let action = use_timed_action();
    let scale_label_id = use_id();
    let labelled_by = scale_label_id.clone();
    let message_id = use_id();
    let label_for = message_id.clone();
    let count_id = use_id();
    let described_by = count_id.clone();
    let question = Signal::derive(move || question_of(rating.get()).to_string());
    let is_send_disabled = Signal::derive(move || {
        let state = action.state().get();
        let is_idle = state == ActionState::Idle;
        let has_message = message.with(|text| has_text(text));
        is_idle && !has_message
    });
    let kind_value = Signal::derive(move || kind.get().value());
    let placeholder = move || kind.get().placeholder();
    let message_value = Signal::derive(move || message.get());
    let count_line = move || message.with(|text| count_line_of(text));
    let change_kind = Callback::new(move |value: &'static str| {
        let next_kind = kind_of(value);
        if let Some(next_kind) = next_kind {
            on_kind_change.run(next_kind);
        }
    });
    let change_rating = Callback::new(move |next_rating: u8| rating.set(next_rating));
    let change_message = Callback::new(move |text: String| message.set(text));
    let attach = Callback::new(move |picked: Attachment| attachment.set(Some(picked)));
    let remove_attachment = Callback::new(move |_: ()| attachment.set(None));
    let send = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let has_message = message.with_untracked(|text| has_text(text));
        if !has_message {
            return;
        }
        action.run(move || on_sent.run(()));
    };
    view! {
        <form on:submit=send class="flex flex-col gap-5">
            <ModalHeader>
                <ModalTitle>"Send feedback"</ModalTitle>
                <ModalDescription>{description_line()}</ModalDescription>
            </ModalHeader>
            <ChoiceSegments
                label="Kind of feedback"
                value=kind_value
                options=KINDS
                on_value_change=change_kind
            />
            <div class="flex flex-col gap-2">
                <span id=scale_label_id class="text-[13px] font-medium">
                    {scale_line()}
                </span>
                <RatingScale rating=rating label_id=labelled_by on_change=change_rating />
            </div>
            <div class="flex flex-col gap-1.5">
                <div class="flex items-baseline justify-between gap-3">
                    <label for=label_for class="text-[13px] font-medium">
                        <Swap swap_key=question kind=SwapKind::Label>
                            {move || question.get()}
                        </Swap>
                    </label>
                    <span class="text-muted-foreground text-xs">"Required"</span>
                </div>
                <Textarea
                    attr:id=message_id
                    attr:required=true
                    attr:maxlength=MESSAGE_LIMIT.to_string()
                    attr:aria-describedby=described_by
                    attr:placeholder=placeholder
                    value=message_value
                    on_value_change=change_message
                    class="min-h-24"
                />
                <p id=count_id class="text-muted-foreground self-end text-xs tabular-nums">
                    {count_line}
                </p>
            </div>
            <AttachSlot attachment=attachment on_attach=attach on_remove=remove_attachment />
            <ModalFooter>
                <ModalCloseButton r#type="button" variant=ButtonVariant::Ghost>
                    "Cancel"
                </ModalCloseButton>
                <ActionButton
                    r#type="submit"
                    state=action.state()
                    labels=SEND_LABELS
                    idle_icon=|| view! { <SendIcon /> }
                    disabled=is_send_disabled
                />
            </ModalFooter>
        </form>
    }
}

#[component]
fn ThanksStep(kind: FeedbackKind, on_send_more: Callback<()>) -> impl IntoView {
    let title = format!("Thanks, {}", first_name_of(&CURRENT_USER));
    let send_more = Callback::new(move |_: ev::MouseEvent| on_send_more.run(()));
    view! {
        <div class="flex flex-col gap-5">
            <ModalHeader class="items-start gap-3">
                <StatusOrb tone=StatusOrbTone::Success />
                <ModalTitle>{title}</ModalTitle>
                <ModalDescription>{thanks_line_of(kind)}</ModalDescription>
            </ModalHeader>
            <ModalFooter>
                <Button variant=ButtonVariant::Ghost on_click=send_more>
                    "Send more feedback"
                </Button>
                <ModalCloseButton variant=ButtonVariant::Outline>"Close"</ModalCloseButton>
            </ModalFooter>
        </div>
    }
}

#[component]
fn StepRow(
    step: Step,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    kind: RwSignal<FeedbackKind>,
    on_sent: Callback<()>,
    on_send_more: Callback<()>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let change_kind = Callback::new(move |next_kind: FeedbackKind| kind.set(next_kind));
    let content = match step {
        Step::Form(_) => view! {
            <FeedbackForm kind=kind on_kind_change=change_kind on_sent=on_sent />
        }
        .into_any(),
        Step::Thanks => view! {
            <ThanksStep kind=kind.get_untracked() on_send_more=on_send_more />
        }
        .into_any(),
    };
    view! { <div style=move || presence.style() node_ref=presence.node()>{content}</div> }
}

#[component]
fn FeedbackContent() -> impl IntoView {
    let kind = RwSignal::new(FeedbackKind::Idea);
    let is_sent = RwSignal::new(false);
    let form_key = RwSignal::new(0_u32);
    let should_reduce_motion = use_prefers_reduced_motion();
    let step_variants = Signal::derive(move || step_variants_of(should_reduce_motion.get()));
    let steps = Signal::derive(move || vec![step_of(is_sent.get(), form_key.get())]);
    let list = use_presence_list(steps, step_key_of, PresenceMode::PopLayout);
    let mark_sent = Callback::new(move |_: ()| is_sent.set(true));
    let send_more = Callback::new(move |_: ()| {
        form_key.update(|previous| *previous += 1);
        is_sent.set(false);
    });
    view! {
        <div class="relative">
            <For each=move || list.rows() key=|row| row.key.clone() let:row>
                <StepRow
                    step=row.item
                    presence=row.presence
                    motion=step_variants
                    kind=kind
                    on_sent=mark_sent
                    on_send_more=send_more
                />
            </For>
        </div>
    }
}

/// Feedback in two steps: a kind, a rating, a message and a screenshot, then
/// a thanks that says who reads it.
#[component]
pub fn Modal09() -> impl IntoView {
    view! {
        <ModalPreview trigger_label="Open send feedback" size=ModalSize::Md>
            <FeedbackContent />
        </ModalPreview>
    }
}

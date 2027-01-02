use std::borrow::Cow;

use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::file_drop::{FileData, FileInput, use_window_file_drop};
use ndekoui_gpui::icons::{ImageIcon, PaperclipIcon, SendIcon, XIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence, use_travel_group,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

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

#[derive(Clone, Debug, PartialEq, Eq)]
enum SlotView {
    File(Attachment),
    Empty,
}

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

fn scale_segment_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .h_7()
        .flex_1()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .text_color(theme().muted_foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .has_data("checked", |look| look.text_color(theme().foreground))
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn scale_thumb_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .z(-10)
        .rounded_full()
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.09))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn scale_track_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .flex()
        .flex_1()
        .gap_0p5()
        .rounded_full()
        .p_0p5()
}

fn attached_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .h_11()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .pr_1p5()
        .pl_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn slot_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.2))
        .text_color(theme().muted_foreground)
        .flex()
        .h_11()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .border_dashed()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.02))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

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
        FeedbackKind::Problem => {
            format!(
                "We reply by e-mail within two working days, at {}",
                CURRENT_USER.email
            )
        }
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

fn rating_of(value: &str) -> Option<u8> {
    let parsed = value.parse::<u8>().ok();
    parsed.filter(|rating| SCALE.contains(rating))
}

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

#[allow(dead_code)]
struct RatingScale {
    key: Key,
    rating: u8,
    label_id: String,
    on_change: EventHandler<u8>,
}

component!(RatingScale);

#[allow(dead_code)]
impl RatingScale {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            rating: 0,
            label_id: String::new(),
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn rating(mut self, rating: u8) -> Self {
        self.rating = rating;
        self
    }

    pub fn label_id(mut self, label_id: impl Into<String>) -> Self {
        self.label_id = label_id.into();
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(u8) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for RatingScale {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            rating, on_change, ..
        } = self;

        let travel = use_travel_group(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let transition = morph_of(should_reduce_motion());
        let change_rating = move |value: String| {
            let next_rating = rating_of(&value);
            if let Some(next_rating) = next_rating {
                on_change.call(next_rating);
            }
        };
        div()
            .look(Look::new().flex().items_center().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Not well"),
            )
            .child(
                RadioGroup::new()
                    .look(scale_track_look())
                    .value(rating.to_string())
                    .on_value_change(change_rating)
                    .children(SCALE.into_iter().map(|step| {
                        html::label()
                            .key(step.to_string())
                            .look(scale_segment_look())
                            .child(
                                RadioGroupItem::new()
                                    .look(Look::new().sr_only())
                                    .value(step.to_string()),
                            )
                            .when(step == rating, |parent| {
                                parent.child(
                                    TravelMark::new(travel, transition).look(scale_thumb_look()),
                                )
                            })
                            .child(step.to_string())
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Very well"),
            )
    }
}

struct AttachedFile {
    key: Key,
    attachment: Attachment,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<()>,
}

component!(AttachedFile);

impl AttachedFile {
    #[track_caller]
    pub fn new(attachment: Attachment, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            attachment,
            presence,
            motion,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(()) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for AttachedFile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            attachment,
            presence,
            motion,
            on_remove,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let remove_label = remove_label_of(&attachment.name);
        div()
            .look(cn([attached_look(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_7()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_md),
                    )
                    .child(ImageIcon::new().look(Look::new().size_3p5())),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(attachment.name.clone()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(attachment.size.clone()),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(remove_label)
                    .on_click(move |_| on_remove.call(()))
                    .child(XIcon::new()),
            )
            .carried(presence)
    }
}

struct EmptySlot {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_attach: EventHandler<Attachment>,
}

component!(EmptySlot);

impl EmptySlot {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
            on_attach: Callback::new(|_| {}),
        }
    }

    pub fn on_attach(mut self, on_attach: impl Fn(Attachment) + 'static) -> Self {
        self.on_attach = Callback::new(on_attach);
        self
    }
}

impl RenderOnce for EmptySlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            motion,
            on_attach,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let file_drop = use_window_file_drop(window, cx, true);
        let pick_file = move |files: Vec<FileData>| {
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
        html::button()
            .look(cn([slot_look(), presence.look()]))
            .on_click(move |_| file_drop.open_picker())
            .child(PaperclipIcon::new().look(Look::new().size_4()))
            .child("Attach a screenshot")
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground.opacity(0.8)))
                    .child("(optional)"),
            )
            .child(
                FileInput::new(file_drop)
                    .accept("image/png,image/jpeg")
                    .on_change(pick_file),
            )
            .carried(presence)
    }
}

fn slot_row_of(
    slot: SlotView,
    key: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_attach: EventHandler<Attachment>,
    on_remove: EventHandler<()>,
) -> AnyElement {
    match slot {
        SlotView::File(attachment) => AttachedFile::new(attachment, presence, motion)
            .key(key)
            .on_remove(move |event| on_remove.call(event))
            .into_any_element(),
        SlotView::Empty => EmptySlot::new(presence, motion)
            .key(key)
            .on_attach(move |event| on_attach.call(event))
            .into_any_element(),
    }
}

struct AttachSlot {
    key: Key,
    attachment: Option<Attachment>,
    on_attach: EventHandler<Attachment>,
    on_remove: EventHandler<()>,
}

component!(AttachSlot);

impl AttachSlot {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            attachment: None,
            on_attach: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn attachment(mut self, attachment: Attachment) -> Self {
        self.attachment = Some(attachment);
        self
    }

    pub fn on_attach(mut self, on_attach: impl Fn(Attachment) + 'static) -> Self {
        self.on_attach = Callback::new(on_attach);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(()) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for AttachSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            attachment,
            on_attach,
            on_remove,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let variants = chip_variants_of(should_reduce_motion());
        let slots = vec![slot_of(attachment)];
        let list = use_presence_list(window, cx, &slots, slot_key_of, PresenceMode::PopLayout);
        let rows = list.rows();
        div()
            .look(Look::new().relative().h_11())
            .children(rows.into_iter().map(|row| {
                slot_row_of(
                    row.item,
                    row.key,
                    row.presence,
                    variants,
                    on_attach.clone(),
                    on_remove.clone(),
                )
            }))
    }
}

struct FeedbackForm {
    key: Key,
    kind: FeedbackKind,
    on_kind_change: EventHandler<FeedbackKind>,
    on_sent: EventHandler<()>,
}

component!(FeedbackForm);

impl FeedbackForm {
    #[track_caller]
    pub fn new(kind: FeedbackKind) -> Self {
        Self {
            key: Key::here(),
            kind,
            on_kind_change: Callback::new(|_| {}),
            on_sent: Callback::new(|_| {}),
        }
    }

    pub fn on_kind_change(mut self, on_kind_change: impl Fn(FeedbackKind) + 'static) -> Self {
        self.on_kind_change = Callback::new(on_kind_change);
        self
    }

    pub fn on_sent(mut self, on_sent: impl Fn(()) + 'static) -> Self {
        self.on_sent = Callback::new(on_sent);
        self
    }
}

impl RenderOnce for FeedbackForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            kind,
            on_kind_change,
            on_sent,
            ..
        } = self;

        let rating = use_signal(window, cx, || FIRST_RATING);
        let message = use_signal(window, cx, String::new);
        let attachment = use_signal(window, cx, || Some(first_attachment()));
        let action = use_timed_action(window, cx);
        let scale_label_id = use_id(window, cx);
        let message_id = use_id(window, cx);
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
        let send = {
            let action = action.clone();
            move |_: FormEvent| {
                prevent_default();
                if !has_message {
                    return;
                }
                action.run({
                    let on_sent = on_sent.clone();
                    move || on_sent.call(())
                });
            }
        };
        control::form(
            send,
            div()
                .look(Look::new().flex().flex_col().gap_5())
                .child(
                    ModalHeader::new()
                        .child(ModalTitle::new().child("Send feedback"))
                        .child(ModalDescription::new().child(description_line())),
                )
                .child(
                    ChoiceSegments::new(KINDS)
                        .label("Kind of feedback")
                        .value(kind.value())
                        .on_value_change(change_kind),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_2())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(scale_line()),
                        )
                        .child(
                            RatingScale::new()
                                .rating(rating())
                                .label_id(scale_label_id.clone())
                                .on_change(move |next_rating: u8| rating.set(next_rating)),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1p5())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .items_baseline()
                                        .justify_between()
                                        .gap_3(),
                                )
                                .child(
                                    html::label()
                                        .look(
                                            Look::new()
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .r#for(message_id.clone())
                                        .child(
                                            Swap::new()
                                                .swap_key(question.to_string())
                                                .kind(SwapKind::Label)
                                                .content(move || question),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child("Required"),
                                ),
                        )
                        .child(
                            Textarea::new()
                                .look(Look::new().min_h_24())
                                .id(message_id)
                                .required(true)
                                .maxlength(MESSAGE_LIMIT.to_string())
                                .placeholder(kind.placeholder())
                                .value(text.clone())
                                .on_value_change(move |next_text: String| message.set(next_text)),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .self_end()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(count_line),
                        ),
                )
                .child(
                    AttachSlot::new()
                        .when_some(attachment(), |parent, attachment| {
                            parent.attachment(attachment)
                        })
                        .on_attach({
                            let attachment = attachment.clone();
                            move |picked: Attachment| attachment.set(Some(picked))
                        })
                        .on_remove(move |_| attachment.set(None)),
                )
                .child(
                    ModalFooter::new()
                        .child(
                            ModalCloseButton::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .child("Cancel"),
                        )
                        .child(
                            ActionButton::new(action.state(), SEND_LABELS)
                                .r#type("submit")
                                .idle_icon(|| SendIcon::new().into_any_element())
                                .disabled(is_send_disabled),
                        ),
                ),
        )
    }
}

struct ThanksStep {
    key: Key,
    kind: FeedbackKind,
    on_send_more: EventHandler<()>,
}

component!(ThanksStep);

impl ThanksStep {
    #[track_caller]
    pub fn new(kind: FeedbackKind) -> Self {
        Self {
            key: Key::here(),
            kind,
            on_send_more: Callback::new(|_| {}),
        }
    }

    pub fn on_send_more(mut self, on_send_more: impl Fn(()) + 'static) -> Self {
        self.on_send_more = Callback::new(on_send_more);
        self
    }
}

impl RenderOnce for ThanksStep {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            kind, on_send_more, ..
        } = self;

        let first_name = first_name_of(&CURRENT_USER);
        let thanks_line = thanks_line_of(kind);
        div()
            .look(Look::new().flex().flex_col().gap_5())
            .child(
                ModalHeader::new()
                    .look(Look::new().items_start().gap_3())
                    .child(StatusOrb::new().tone(StatusOrbTone::Success))
                    .child(ModalTitle::new().child(format!("Thanks, {first_name}")))
                    .child(ModalDescription::new().child(thanks_line)),
            )
            .child(
                ModalFooter::new()
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .on_click(move |_| on_send_more.call(()))
                            .child("Send more feedback"),
                    )
                    .child(
                        ModalCloseButton::new()
                            .variant(ButtonVariant::Outline)
                            .child("Close"),
                    ),
            )
    }
}

struct StepRow {
    key: Key,
    step: Step,
    presence: PresenceRow,
    motion: PresenceMotion,
    kind: FeedbackKind,
    on_kind_change: EventHandler<FeedbackKind>,
    on_sent: EventHandler<()>,
    on_send_more: EventHandler<()>,
}

component!(StepRow);

impl StepRow {
    #[track_caller]
    pub fn new(
        step: Step,
        presence: PresenceRow,
        motion: PresenceMotion,
        kind: FeedbackKind,
    ) -> Self {
        Self {
            key: Key::here(),
            step,
            presence,
            motion,
            kind,
            on_kind_change: Callback::new(|_| {}),
            on_sent: Callback::new(|_| {}),
            on_send_more: Callback::new(|_| {}),
        }
    }

    pub fn on_kind_change(mut self, on_kind_change: impl Fn(FeedbackKind) + 'static) -> Self {
        self.on_kind_change = Callback::new(on_kind_change);
        self
    }

    pub fn on_sent(mut self, on_sent: impl Fn(()) + 'static) -> Self {
        self.on_sent = Callback::new(on_sent);
        self
    }

    pub fn on_send_more(mut self, on_send_more: impl Fn(()) + 'static) -> Self {
        self.on_send_more = Callback::new(on_send_more);
        self
    }
}

impl RenderOnce for StepRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            step,
            presence,
            motion,
            kind,
            on_kind_change,
            on_sent,
            on_send_more,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let content = match step {
            Step::Form(_) => FeedbackForm::new(kind)
                .on_kind_change(move |event| on_kind_change.call(event))
                .on_sent(move |event| on_sent.call(event))
                .into_any_element(),
            Step::Thanks => ThanksStep::new(kind)
                .on_send_more(move |event| on_send_more.call(event))
                .into_any_element(),
        };
        div().look(presence.look()).child(content).carried(presence)
    }
}

struct FeedbackContent {
    key: Key,
}

component!(FeedbackContent);

impl FeedbackContent {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FeedbackContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let kind = use_signal(window, cx, || FeedbackKind::Idea);
        let is_sent = use_signal(window, cx, || false);
        let form_key = use_signal(window, cx, || 0_u32);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let step_variants = step_variants_of(should_reduce_motion());
        let steps = vec![step_of(is_sent(), form_key())];
        let list = use_presence_list(window, cx, &steps, step_key_of, PresenceMode::PopLayout);
        let rows = list.rows();
        let send_more = {
            let is_sent = is_sent.clone();
            move |_| {
                *form_key.write() += 1;
                is_sent.set(false);
            }
        };
        div()
            .look(Look::new().relative())
            .children(rows.into_iter().map(|row| {
                StepRow::new(row.item, row.presence, step_variants, kind())
                    .key(row.key.clone())
                    .on_kind_change({
                        let kind = kind.clone();
                        move |next_kind: FeedbackKind| kind.set(next_kind)
                    })
                    .on_sent({
                        let is_sent = is_sent.clone();
                        move |_| is_sent.set(true)
                    })
                    .on_send_more(send_more)
            }))
    }
}

fn feedback(_: ()) -> AnyElement {
    FeedbackContent::new().into_any_element()
}

pub struct Modal09 {
    key: Key,
}

component!(Modal09);
ndekoui_gpui::default_new!(Modal09);

#[allow(dead_code)]
impl Modal09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Modal09 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ModalPreview::new(feedback)
            .trigger_label("Open send feedback")
            .size(ModalSize::Md)
    }
}

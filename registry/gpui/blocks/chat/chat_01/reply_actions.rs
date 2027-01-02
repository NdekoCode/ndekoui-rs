use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{CheckIcon, CopyIcon, ThumbsUpIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_message::MessageActions;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::data::Feedback;
use super::use_copied::{CopyStatus, use_copied};

fn action_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .when_data("aria-pressed", |look| {
            look.bg(theme().foreground.opacity(0.06))
                .text_color(theme().foreground)
        })
}

fn copy_tooltip_of(status: CopyStatus) -> &'static str {
    match status {
        CopyStatus::Idle => "Copy",
        CopyStatus::Copied => "Copied",
        CopyStatus::Failed => "Couldn’t copy, select the text instead",
    }
}

fn toggled(current: Option<Feedback>, choice: Feedback) -> Option<Feedback> {
    if current == Some(choice) {
        return None;
    }
    Some(choice)
}

struct ActionButton {
    key: Key,
    tooltip: &'static str,
    pressed: Option<bool>,
    on_press: EventHandler<()>,
    children: Vec<AnyElement>,
}

component!(ActionButton);

impl ActionButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            tooltip: "",
            pressed: None,
            on_press: Callback::new(|_| {}),
            children: Vec::new(),
        }
    }

    pub fn tooltip(mut self, tooltip: &'static str) -> Self {
        self.tooltip = tooltip;
        self
    }

    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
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
            pressed,
            on_press,
            children,
            ..
        } = self;

        let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let looks = cn([look, action_button_look()]);
        let is_pressed = pressed.map(|is_pressed| is_pressed.to_string());
        Tooltip::new()
            .child(
                TooltipTrigger::new()
                    .look(looks)
                    .on_click(move |_| on_press.call(()))
                    .aria_label(tooltip)
                    .aria_pressed(is_pressed.as_deref() == Some("true"))
                    .children(children),
            )
            .child(TooltipContent::new().child(tooltip))
    }
}

pub struct ReplyActions {
    key: Key,
    text: String,
    feedback: Option<Feedback>,
    on_feedback: EventHandler<Option<Feedback>>,
}

component!(ReplyActions);
ndekoui_gpui::default_new!(ReplyActions);

#[allow(dead_code)]
impl ReplyActions {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            feedback: None,
            on_feedback: Callback::new(|_| {}),
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn feedback(mut self, feedback: Feedback) -> Self {
        self.feedback = Some(feedback);
        self
    }

    pub fn on_feedback(mut self, on_feedback: impl Fn(Option<Feedback>) + 'static) -> Self {
        self.on_feedback = Callback::new(on_feedback);
        self
    }
}

impl RenderOnce for ReplyActions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            text,
            feedback,
            on_feedback,
            ..
        } = self;

        let copied = use_copied(window, cx);
        let status = (copied.status)();
        let is_copied = status == CopyStatus::Copied;
        let is_helpful = feedback == Some(Feedback::Helpful);
        let is_not_helpful = feedback == Some(Feedback::NotHelpful);
        let tooltip = copy_tooltip_of(status);
        let helpful_next = toggled(feedback, Feedback::Helpful);
        let not_helpful_next = toggled(feedback, Feedback::NotHelpful);
        MessageActions::new()
            .look(Look::new().ml_neg_1p5())
            .child(
                ActionButton::new()
                    .tooltip(tooltip)
                    .on_press(move |()| copied.copy(text.clone()))
                    .child(
                        Swap::new()
                            .swap_key(is_copied.to_string())
                            .content(move || {
                                Roots::new()
                                    .when(is_copied, |parent| {
                                        parent.child(CheckIcon::new().look(Look::new().size_3p5()))
                                    })
                                    .when(!is_copied, |parent| {
                                        parent.child(CopyIcon::new().look(Look::new().size_3p5()))
                                    })
                            }),
                    ),
            )
            .child(
                ActionButton::new()
                    .tooltip("Helpful")
                    .pressed(is_helpful)
                    .on_press({
                        let on_feedback = on_feedback.clone();
                        move |()| on_feedback.call(helpful_next)
                    })
                    .child(ThumbsUpIcon::new().look(Look::new().size_3p5())),
            )
            .child(
                ActionButton::new()
                    .tooltip("Not helpful")
                    .pressed(is_not_helpful)
                    .on_press(move |()| on_feedback.call(not_helpful_next))
                    .child(ThumbsUpIcon::new().look(Look::new().size_3p5().rotate(180.0))),
            )
    }
}

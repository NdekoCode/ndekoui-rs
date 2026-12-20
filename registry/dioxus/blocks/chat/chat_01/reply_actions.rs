use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, CopyIcon, ThumbsUpIcon};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_message::MessageActions;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::data::Feedback;
use super::use_copied::{CopyStatus, use_copied};

const ACTION_BUTTON: &str =
    "text-muted-foreground aria-pressed:bg-foreground/[0.06] aria-pressed:text-foreground";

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

/// An icon action under a reply, its tooltip and its accessible name
/// saying what it does.
#[component]
fn ActionButton(
    tooltip: &'static str,
    pressed: Option<bool>,
    on_press: EventHandler<()>,
    children: Element,
) -> Element {
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let classes = cn(&[&look, ACTION_BUTTON]);
    let is_pressed = pressed.map(|is_pressed| is_pressed.to_string());
    rsx! {
        Tooltip {
            TooltipTrigger {
                class: classes,
                onclick: move |_| on_press.call(()),
                aria_label: tooltip,
                aria_pressed: is_pressed,
                {children}
            }
            TooltipContent { "{tooltip}" }
        }
    }
}

/// Copy the reply, or say whether it helped.
#[component]
pub fn ReplyActions(
    text: String,
    feedback: Option<Feedback>,
    on_feedback: EventHandler<Option<Feedback>>,
) -> Element {
    let copied = use_copied();
    let status = (copied.status)();
    let is_copied = status == CopyStatus::Copied;
    let is_helpful = feedback == Some(Feedback::Helpful);
    let is_not_helpful = feedback == Some(Feedback::NotHelpful);
    let tooltip = copy_tooltip_of(status);
    let helpful_next = toggled(feedback, Feedback::Helpful);
    let not_helpful_next = toggled(feedback, Feedback::NotHelpful);
    rsx! {
        MessageActions { class: "-ms-1.5",
            ActionButton { tooltip, on_press: move |()| copied.copy(text.clone()),
                Swap { swap_key: "{is_copied}",
                    if is_copied {
                        CheckIcon { class: "size-3.5" }
                    }
                    if !is_copied {
                        CopyIcon { class: "size-3.5" }
                    }
                }
            }
            ActionButton {
                tooltip: "Helpful",
                pressed: is_helpful,
                on_press: move |()| on_feedback.call(helpful_next),
                ThumbsUpIcon { class: "size-3.5" }
            }
            ActionButton {
                tooltip: "Not helpful",
                pressed: is_not_helpful,
                on_press: move |()| on_feedback.call(not_helpful_next),
                ThumbsUpIcon { class: "size-3.5 rotate-180" }
            }
        }
    }
}

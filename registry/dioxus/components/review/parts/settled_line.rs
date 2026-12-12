//! What a card becomes once it is settled: one line that says what
//! happened, and the way back.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

/// One line that says what happened, with an action to undo it. The action
/// is the focus hand-off stop of the settled card.
#[component]
pub fn SettledLine(
    icon: Element,
    action_label: &'static str,
    action_icon: Element,
    on_action: EventHandler<()>,
    /// Shows the action held down, for a demonstration that presses it.
    #[props(default)]
    is_action_pressed: bool,
    #[props(default)] class: &'static str,
    children: Element,
) -> Element {
    let classes = cn(&[
        "flex items-start gap-2.5 py-2.5 ps-3.5 pe-2.5 text-[13px]",
        class,
    ]);
    let pressed = pressed_quiet_of(is_action_pressed);
    let action_class = cn(&["text-muted-foreground shrink-0", pressed]);
    rsx! {
        div { class: classes,
            span { class: "mt-1 flex shrink-0 items-center", {icon} }
            p { class: "min-w-0 flex-1 py-1 leading-5", {children} }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                "data-hand-off": "",
                onclick: move |_| on_action.call(()),
                class: action_class,
                {action_icon}
                {action_label}
            }
        }
    }
}

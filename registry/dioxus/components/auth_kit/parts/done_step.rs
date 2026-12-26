use dioxus::prelude::*;

use crate::components::ui::auth_card::AuthHead;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

#[component]
pub fn DoneStep(
    #[props(into)] title: String,
    #[props(into)] action: String,
    on_action: EventHandler<()>,
    children: Element,
) -> Element {
    rsx! {
        div { role: "status",
            AuthHead {
                mark: rsx! {
                    StatusOrb { tone: StatusOrbTone::Success }
                },
                title,
                {children}
            }
        }
        Button {
            r#type: "button",
            variant: ButtonVariant::Outline,
            size: ButtonSize::Lg,
            class: "w-full",
            onclick: move |_| on_action.call(()),
            "{action}"
        }
    }
}

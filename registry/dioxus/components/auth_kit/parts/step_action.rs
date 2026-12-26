use dioxus::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn variant_of(is_quiet: bool) -> ButtonVariant {
    if is_quiet {
        return ButtonVariant::Ghost;
    }
    ButtonVariant::Outline
}

#[component]
pub fn StepAction(
    #[props(default)] is_quiet: bool,
    #[props(default)] disabled: bool,
    on_action: EventHandler<()>,
    children: Element,
) -> Element {
    rsx! {
        Button {
            r#type: "button",
            variant: variant_of(is_quiet),
            size: ButtonSize::Lg,
            disabled,
            class: "w-full",
            onclick: move |_| on_action.call(()),
            {children}
        }
    }
}

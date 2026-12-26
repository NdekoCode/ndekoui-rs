use dioxus::prelude::*;
use ndekoui_dioxus::icons::MaximizeIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

#[component]
pub fn FullPageButton(
    href: String,
    title: &'static str,
    #[props(default)] class: &'static str,
) -> Element {
    let label = format!("Open {title} full page in a new tab");
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            class,
            href,
            aria_label: label,
            "target": "_blank",
            "rel": "noreferrer",
            MaximizeIcon {}
        }
    }
}

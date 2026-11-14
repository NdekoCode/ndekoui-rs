//! The quiet icon that opens an item alone on a page of its own, in a new
//! tab, where it can be shown or filmed, as `app/_site/full-page-button.tsx`
//! draws it.
//!
//! ndekoui also names the button in a tooltip, "Open full page". The tooltip
//! is a primitive still to port, so until then the button only has the name a
//! screen reader speaks.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::MaximizeIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

#[component]
pub fn FullPageButton(
    /// The address of the item's own page.
    href: String,
    /// The item's title, such as `Button`.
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
            // The link's own attributes reach it through the button's list
            // of attributes.
            "target": "_blank",
            "rel": "noreferrer",
            MaximizeIcon {}
        }
    }
}

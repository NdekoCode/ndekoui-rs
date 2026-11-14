//! The quiet icon that opens an item alone on a page of its own, in a new
//! tab, where it can be shown or filmed, as `app/_site/full-page-button.tsx`
//! draws it.
//!
//! ndekoui also names the button in a tooltip, "Open full page". The tooltip
//! is a primitive still to port, so until then the button only has the name a
//! screen reader speaks.

use leptos::prelude::*;
use ndekoui_leptos::icons::MaximizeIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

#[component]
pub fn FullPageButton(
    /// The address of the item's own page.
    href: String,
    /// The item's title, such as `Button`.
    title: &'static str,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let label = format!("Open {title} full page in a new tab");
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            class=class
            href=href
            attr:aria-label=label
            attr:target="_blank"
            attr:rel="noreferrer"
        >
            <MaximizeIcon />
        </Button>
    }
}

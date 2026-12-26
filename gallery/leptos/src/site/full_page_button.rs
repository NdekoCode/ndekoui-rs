use leptos::prelude::*;
use ndekoui_leptos::icons::MaximizeIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

#[component]
pub fn FullPageButton(
    href: String,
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

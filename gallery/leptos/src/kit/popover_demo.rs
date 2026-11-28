//! The popover demo, as `app/kit/_demos/overlays-demos.tsx` draws it in
//! ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ShareIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::input::Input;
use crate::components::ui::popover::{
    Popover, PopoverContent, PopoverDescription, PopoverTitle, PopoverTrigger,
};
use crate::site::copy_button::CopyButton;

const SHARE_LINK: &str = "https://atlas.example.com/p/website-redesign";

/// A share button whose popover holds the project's link and a button that
/// copies it.
#[component]
pub fn PopoverDemo() -> impl IntoView {
    let variant_classes = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let trigger_classes = cn(&[&variant_classes]);
    view! {
        <Popover>
            <PopoverTrigger class=trigger_classes>
                <ShareIcon />
                "Share"
            </PopoverTrigger>
            <PopoverContent class="flex w-80 flex-col gap-3">
                <div class="flex flex-col gap-1">
                    <PopoverTitle>"Share this project"</PopoverTitle>
                    <PopoverDescription>"Anyone with the link can view it."</PopoverDescription>
                </div>
                <div class="flex items-center gap-2">
                    <Input
                        default_value=SHARE_LINK
                        attr:readonly=true
                        attr:aria-label="Project link"
                    />
                    <CopyButton value=SHARE_LINK.to_string() label="Copy link" />
                </div>
            </PopoverContent>
        </Popover>
    }
}

/// The demo, as the catalogue draws it.
pub fn render() -> AnyView {
    view! { <PopoverDemo /> }.into_any()
}

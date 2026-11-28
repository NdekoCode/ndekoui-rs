//! The popover demo, as `app/kit/_demos/overlays-demos.tsx` draws it in
//! ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ShareIcon;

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
pub fn PopoverDemo() -> Element {
    let variant_classes = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let trigger_classes = cn(&[&variant_classes]);
    rsx! {
        Popover {
            PopoverTrigger { class: trigger_classes,
                ShareIcon {}
                "Share"
            }
            PopoverContent { class: "flex w-80 flex-col gap-3",
                div { class: "flex flex-col gap-1",
                    PopoverTitle { "Share this project" }
                    PopoverDescription { "Anyone with the link can view it." }
                }
                div { class: "flex items-center gap-2",
                    Input {
                        default_value: SHARE_LINK,
                        readonly: true,
                        aria_label: "Project link",
                    }
                    CopyButton { value: SHARE_LINK.to_string(), label: "Copy link" }
                }
            }
        }
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> Element {
    rsx! {
        PopoverDemo {}
    }
}

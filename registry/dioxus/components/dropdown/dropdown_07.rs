use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronDownIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};

/// One option at a time, marked when picked.
#[component]
pub fn Dropdown07() -> Element {
    let mut framework = use_signal(|| "nextjs".to_string());
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class,
                "Framework"
                ChevronDownIcon { class: "-me-1 opacity-60" }
            }
            DropdownMenuContent {
                DropdownMenuRadioGroup {
                    value: "{framework()}",
                    on_value_change: move |value: String| framework.set(value),
                    DropdownMenuRadioItem { value: "nextjs", close_on_click: true, "Next.js" }
                    DropdownMenuRadioItem {
                        value: "sveltekit",
                        close_on_click: true,
                        disabled: true,
                        "SvelteKit"
                    }
                    DropdownMenuRadioItem { value: "remix", close_on_click: true, "Remix" }
                    DropdownMenuRadioItem { value: "astro", close_on_click: true, "Astro" }
                }
            }
        }
    }
}

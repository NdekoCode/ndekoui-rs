use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronDownIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuTrigger,
};

/// Options that toggle on and off while the menu stays open.
#[component]
pub fn Dropdown06() -> Element {
    let mut has_nextjs = use_signal(|| false);
    let mut has_sveltekit = use_signal(|| true);
    let mut has_remix = use_signal(|| false);
    let mut has_astro = use_signal(|| false);
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let checked = has_nextjs();
    let checked_2 = has_sveltekit();
    let checked_3 = has_remix();
    let checked_4 = has_astro();
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class,
                "Frameworks"
                ChevronDownIcon { class: "-me-1 opacity-60" }
            }
            DropdownMenuContent {
                DropdownMenuCheckboxItem {
                    checked,
                    on_checked_change: move |value: bool| has_nextjs.set(value),
                    "Next.js"
                }
                DropdownMenuCheckboxItem {
                    checked: checked_2,
                    on_checked_change: move |value: bool| has_sveltekit.set(value),
                    "SvelteKit"
                }
                DropdownMenuCheckboxItem {
                    checked: checked_3,
                    on_checked_change: move |value: bool| has_remix.set(value),
                    disabled: true,
                    "Remix"
                }
                DropdownMenuCheckboxItem {
                    checked: checked_4,
                    on_checked_change: move |value: bool| has_astro.set(value),
                    "Astro"
                }
            }
        }
    }
}

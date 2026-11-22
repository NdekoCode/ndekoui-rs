use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronDownIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuTrigger,
};

/// Options that toggle on and off while the menu stays open.
#[component]
pub fn Dropdown06() -> impl IntoView {
    let has_nextjs = RwSignal::new(false);
    let has_sveltekit = RwSignal::new(true);
    let has_remix = RwSignal::new(false);
    let has_astro = RwSignal::new(false);
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let checked = Signal::derive(move || has_nextjs.get());
    let checked_2 = Signal::derive(move || has_sveltekit.get());
    let checked_3 = Signal::derive(move || has_remix.get());
    let checked_4 = Signal::derive(move || has_astro.get());
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=class>
                "Frameworks"
                <ChevronDownIcon class="-me-1 opacity-60" />
            </DropdownMenuTrigger>
            <DropdownMenuContent>
                <DropdownMenuCheckboxItem
                    checked=checked
                    on_checked_change=move |value: bool| has_nextjs.set(value)
                >
                    "Next.js"
                </DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem
                    checked=checked_2
                    on_checked_change=move |value: bool| has_sveltekit.set(value)
                >
                    "SvelteKit"
                </DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem
                    checked=checked_3
                    on_checked_change=move |value: bool| has_remix.set(value)
                    disabled=true
                >
                    "Remix"
                </DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem
                    checked=checked_4
                    on_checked_change=move |value: bool| has_astro.set(value)
                >
                    "Astro"
                </DropdownMenuCheckboxItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

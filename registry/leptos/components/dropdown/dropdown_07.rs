use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronDownIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};

/// One option at a time, marked when picked.
#[component]
pub fn Dropdown07() -> impl IntoView {
    let framework = RwSignal::new("nextjs".to_string());
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let value = Signal::derive(move || framework.get());
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=class>
                "Framework"
                <ChevronDownIcon class="-me-1 opacity-60" />
            </DropdownMenuTrigger>
            <DropdownMenuContent>
                <DropdownMenuRadioGroup
                    value=value
                    on_value_change=move |value: String| framework.set(value)
                >
                    <DropdownMenuRadioItem value="nextjs" close_on_click=true>
                        "Next.js"
                    </DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="sveltekit" close_on_click=true disabled=true>
                        "SvelteKit"
                    </DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="remix" close_on_click=true>
                        "Remix"
                    </DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="astro" close_on_click=true>
                        "Astro"
                    </DropdownMenuRadioItem>
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

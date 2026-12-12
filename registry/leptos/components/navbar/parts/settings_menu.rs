use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::SettingsIcon;
use ndekoui_leptos::position::Align;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

/// A settings button that opens the settings sections.
#[component]
pub fn SettingsMenu() -> impl IntoView {
    let trigger_class = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::Icon),
        "text-muted-foreground",
    ]);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class attr:aria-label="Open settings menu">
                <SettingsIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End class="max-w-64">
                <DropdownMenuItem>"Appearance"</DropdownMenuItem>
                <DropdownMenuItem>"Preferences"</DropdownMenuItem>
                <DropdownMenuItem>"API settings"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

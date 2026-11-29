use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronDownIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuItemVariant, DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuSub,
    DropdownMenuSubContent, DropdownMenuSubTrigger, DropdownMenuTrigger,
};
use crate::components::ui::kbd::{Kbd, KbdGroup};

fn key_of(key: &'static str) -> impl IntoView + use<> {
    view! { <Kbd>{key}</Kbd> }
}

#[component]
fn Shortcut(keys: &'static [&'static str]) -> impl IntoView {
    let keys = keys.iter().copied().map(key_of);
    let keys = keys.collect_view();
    view! {
        <DropdownMenuShortcut>
            <KbdGroup>{keys}</KbdGroup>
        </DropdownMenuShortcut>
    }
}

/// Grouped actions with keyboard shortcuts and a submenu.
#[component]
pub fn Dropdown08() -> impl IntoView {
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let keys = &["⌘", "E"];
    let keys_2 = &["⌘", "D"];
    let keys_3 = &["⌘", "A"];
    let keys_4 = &["⌘", "⌫"];
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=class>
                "Options"
                <ChevronDownIcon class="-me-1 opacity-60" />
            </DropdownMenuTrigger>
            <DropdownMenuContent>
                <DropdownMenuGroup>
                    <DropdownMenuItem>
                        "Edit"
                        <Shortcut keys=keys />
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        "Duplicate"
                        <Shortcut keys=keys_2 />
                    </DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem>
                        "Archive"
                        <Shortcut keys=keys_3 />
                    </DropdownMenuItem>
                    <DropdownMenuSub>
                        <DropdownMenuSubTrigger>"More"</DropdownMenuSubTrigger>
                        <DropdownMenuSubContent>
                            <DropdownMenuItem>"Move to project"</DropdownMenuItem>
                            <DropdownMenuItem>"Move to folder"</DropdownMenuItem>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem>"Advanced options"</DropdownMenuItem>
                        </DropdownMenuSubContent>
                    </DropdownMenuSub>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem>"Share"</DropdownMenuItem>
                    <DropdownMenuItem>"Add to favorites"</DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuItem variant=DropdownMenuItemVariant::Destructive>
                    "Delete"
                    <Shortcut keys=keys_4 />
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

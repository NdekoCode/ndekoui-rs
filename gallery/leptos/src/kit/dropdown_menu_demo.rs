//! The dropdown menu's demo, as `DropdownMenuDemo` in
//! `app/kit/_demos/actions-demos.tsx` draws it in ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::icons::{CopyIcon, EllipsisIcon, LinkIcon, PencilIcon, TrashIcon};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuItemVariant, DropdownMenuLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuSub, DropdownMenuSubContent,
    DropdownMenuSubTrigger, DropdownMenuTrigger,
};

/// A project's actions behind an icon button: plain items, a submenu, a
/// setting, a choice of order and a destructive action.
#[component]
pub fn DropdownMenuDemo() -> impl IntoView {
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Icon);

    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class attr:aria-label="Project actions">
                <EllipsisIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-56">
                <DropdownMenuItem>
                    <PencilIcon />
                    "Rename"
                    <DropdownMenuShortcut>"R"</DropdownMenuShortcut>
                </DropdownMenuItem>
                <DropdownMenuItem>
                    <CopyIcon />
                    "Duplicate"
                </DropdownMenuItem>
                <DropdownMenuItem>
                    <LinkIcon />
                    "Copy link"
                </DropdownMenuItem>
                <DropdownMenuSub>
                    <DropdownMenuSubTrigger>"Move to"</DropdownMenuSubTrigger>
                    <DropdownMenuSubContent>
                        <DropdownMenuItem>"Design"</DropdownMenuItem>
                        <DropdownMenuItem>"Engineering"</DropdownMenuItem>
                        <DropdownMenuItem>"Marketing"</DropdownMenuItem>
                    </DropdownMenuSubContent>
                </DropdownMenuSub>
                <DropdownMenuSeparator />
                <DropdownMenuCheckboxItem default_checked=true>
                    "Show completed tasks"
                </DropdownMenuCheckboxItem>
                <DropdownMenuSeparator />
                <DropdownMenuLabel>"Sort by"</DropdownMenuLabel>
                <DropdownMenuRadioGroup default_value="updated">
                    <DropdownMenuRadioItem value="updated">"Last updated"</DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="name">"Name"</DropdownMenuRadioItem>
                </DropdownMenuRadioGroup>
                <DropdownMenuSeparator />
                <DropdownMenuItem variant=DropdownMenuItemVariant::Destructive>
                    <TrashIcon />
                    "Delete project"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

/// Draws the demo on its tile and its page.
pub fn render() -> AnyView {
    view! { <DropdownMenuDemo /> }.into_any()
}

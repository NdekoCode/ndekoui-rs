use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    BoltIcon, ChevronDownIcon, CopyPlusIcon, FilesIcon, Layers2Icon, TrashIcon,
};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuItemVariant, DropdownMenuSeparator, DropdownMenuTrigger,
};

/// Actions in groups split by hairlines, delete last on its own.
#[component]
pub fn Dropdown04() -> impl IntoView {
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=class>
                "Frame options"
                <ChevronDownIcon class="-me-1 opacity-60" />
            </DropdownMenuTrigger>
            <DropdownMenuContent>
                <DropdownMenuGroup>
                    <DropdownMenuItem>
                        <CopyPlusIcon />
                        "Copy"
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <BoltIcon />
                        "Edit"
                    </DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem>
                        <Layers2Icon />
                        "Group"
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <FilesIcon />
                        "Clone"
                    </DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuItem variant=DropdownMenuItemVariant::Destructive>
                    <TrashIcon />
                    "Delete"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

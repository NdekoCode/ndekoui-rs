use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    BoltIcon, ChevronDownIcon, CopyPlusIcon, FilesIcon, Layers2Icon, TrashIcon,
};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel, DropdownMenuItem,
    DropdownMenuItemVariant, DropdownMenuSeparator, DropdownMenuTrigger,
};

/// Each group of actions opens with a short label.
#[component]
pub fn Dropdown05() -> impl IntoView {
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=class>
                "Component"
                <ChevronDownIcon class="-me-1 opacity-60" />
            </DropdownMenuTrigger>
            <DropdownMenuContent>
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"Selection"</DropdownMenuGroupLabel>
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
                    <DropdownMenuGroupLabel>"Layers"</DropdownMenuGroupLabel>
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

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BoltIcon, ChevronDownIcon, CopyPlusIcon, FilesIcon, Layers2Icon};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

/// Each action leads with a muted icon.
#[component]
pub fn Dropdown03() -> impl IntoView {
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=class>
                "Layer options"
                <ChevronDownIcon class="-me-1 opacity-60" />
            </DropdownMenuTrigger>
            <DropdownMenuContent>
                <DropdownMenuItem>
                    <CopyPlusIcon />
                    "Copy"
                </DropdownMenuItem>
                <DropdownMenuItem>
                    <BoltIcon />
                    "Edit"
                </DropdownMenuItem>
                <DropdownMenuItem>
                    <Layers2Icon />
                    "Group"
                </DropdownMenuItem>
                <DropdownMenuItem>
                    <FilesIcon />
                    "Clone"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

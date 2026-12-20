use leptos::prelude::*;
use ndekoui_leptos::icons::{
    ChevronsUpDownIcon, CommandIcon, LifeBuoyIcon, LogOutIcon, SettingsIcon, UserIcon,
};
use ndekoui_leptos::position::{Align, Side};

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;

use super::data::Person;
use super::sidebar_parts::PersonAvatar;

const TRIGGER: &str = "flex h-9 w-full min-w-0 items-center gap-2 rounded-md px-1 text-left outline-none transition-colors duration-150 hover:bg-foreground/5 data-popup-open:bg-foreground/5 focus-visible:ring-[3px] focus-visible:ring-ring/25";

/// Who is signed in, then the account's pages and the way out.
#[component]
fn AccountMenuItems(person: &'static Person) -> impl IntoView {
    view! {
        <div class="flex items-center gap-2.5 px-2 py-2">
            <PersonAvatar person=person />
            <div class="min-w-0">
                <p class="truncate text-[13px] font-medium">{person.name}</p>
                <p class="text-muted-foreground truncate text-xs">{person.role}</p>
            </div>
        </div>
        <DropdownMenuSeparator />
        <DropdownMenuItem>
            <UserIcon />
            "Profile"
        </DropdownMenuItem>
        <DropdownMenuItem>
            <SettingsIcon />
            "Preferences"
        </DropdownMenuItem>
        <DropdownMenuItem>
            <CommandIcon />
            "Keyboard shortcuts"
            <Kbd class="ml-auto">"?"</Kbd>
        </DropdownMenuItem>
        <DropdownMenuItem>
            <LifeBuoyIcon />
            "Help and docs"
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem variant=DropdownMenuItemVariant::Destructive>
            <LogOutIcon />
            "Log out"
        </DropdownMenuItem>
    }
}

/// The signed-in person at the foot of the sidebar, opening their account menu. On the rail
/// only the face shows.
#[component]
pub fn AccountMenu(
    person: &'static Person,
    #[prop(into)] is_collapsed: Signal<bool>,
) -> impl IntoView {
    let trigger_label = format!("Account: {}", person.name);
    let is_expanded = move || !is_collapsed.get();
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=TRIGGER attr:aria-label=trigger_label>
                <PersonAvatar person=person class="size-6 text-[10px]" />
                <Show when=is_expanded>
                    <span class="min-w-0 flex-1 truncate text-[13px] font-medium">{person.name}</span>
                    <ChevronsUpDownIcon class="text-muted-foreground size-3.5 shrink-0" />
                </Show>
            </DropdownMenuTrigger>
            <DropdownMenuContent side=Side::Top align=Align::Start class="w-60">
                <AccountMenuItems person=person />
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

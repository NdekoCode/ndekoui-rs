use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    BellIcon, ChevronsUpDownIcon, CommandIcon, LifeBuoyIcon, LogOutIcon, UserIcon,
};
use ndekoui_leptos::position::{Align, Side};

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;

use super::data::{PageId, Person};
use super::sidebar_parts::PersonAvatar;

const TRIGGER: &str = "flex h-9 w-full min-w-0 items-center gap-2 rounded-md px-1.5 text-left outline-none transition-colors duration-150 hover:bg-foreground/5 data-popup-open:bg-foreground/5 focus-visible:ring-[3px] focus-visible:ring-ring/25";

/// Who is signed in, then the account's pages and the way out.
#[component]
fn AccountMenuItems(
    person: &'static Person,
    name: Signal<String>,
    role: Signal<String>,
    photo: Signal<String>,
    on_open_settings: Callback<PageId>,
) -> impl IntoView {
    let open_profile = move |_: MouseEvent| on_open_settings.run(PageId::Profile);
    let open_notifications = move |_: MouseEvent| on_open_settings.run(PageId::Notifications);
    view! {
        <div class="flex items-center gap-2.5 px-2 py-2">
            <PersonAvatar person=person photo=photo />
            <div class="min-w-0">
                <p class="truncate text-[13px] font-medium">{move || name.get()}</p>
                <p class="text-muted-foreground truncate text-xs">{move || role.get()}</p>
            </div>
        </div>
        <DropdownMenuSeparator />
        <DropdownMenuItem on_click=open_profile>
            <UserIcon />
            "Profile"
        </DropdownMenuItem>
        <DropdownMenuItem on_click=open_notifications>
            <BellIcon />
            "Notifications"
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

/// The signed-in person at the foot of the sidebar, opening their account menu. The name, the
/// title and the photo follow the profile as last saved.
#[component]
pub fn AccountMenu(
    person: &'static Person,
    #[prop(into)] name: Signal<String>,
    #[prop(into)] role: Signal<String>,
    #[prop(into)] photo: Signal<String>,
    on_open_settings: Callback<PageId>,
) -> impl IntoView {
    let trigger_label = move || format!("Account: {}", name.get());
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=TRIGGER attr:aria-label=trigger_label>
                <PersonAvatar person=person photo=photo class="size-6 text-[10px]" />
                <span class="min-w-0 flex-1 truncate text-[13px] font-medium">
                    {move || name.get()}
                </span>
                <ChevronsUpDownIcon class="text-muted-foreground size-3.5 shrink-0" />
            </DropdownMenuTrigger>
            <DropdownMenuContent side=Side::Top align=Align::Start class="w-60">
                <AccountMenuItems
                    person=person
                    name=name
                    role=role
                    photo=photo
                    on_open_settings=on_open_settings
                />
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

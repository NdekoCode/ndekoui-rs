use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    ChartBarIcon, CreditCardIcon, EllipsisIcon, Icon, IconProps, InboxIcon, LogOutIcon,
    PackageIcon, SlidersIcon, UserIcon, UsersIcon,
};
use ndekoui_leptos::position::{Align, Side};

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::user_menu::parts::face::{FACE_CHEVRON, FACE_TRIGGER, Face, notice};

struct Row {
    label: &'static str,
    icon: Icon,
}

static ROWS: [Row; 4] = [
    Row {
        label: "Inbox",
        icon: InboxIcon,
    },
    Row {
        label: "Orders",
        icon: PackageIcon,
    },
    Row {
        label: "Customers",
        icon: UsersIcon,
    },
    Row {
        label: "Reports",
        icon: ChartBarIcon,
    },
];

const PANEL: &str = "bg-sidebar hairline-ring ring-border flex h-96 w-full min-w-0 max-w-60 flex-col rounded-xl p-2";

const NAV_ROW: &str = "hover:bg-foreground/5 focus-visible:ring-ring/25 aria-[current=page]:bg-foreground/[0.07] flex h-8 w-full items-center gap-2 rounded-md px-2 text-left text-[13px] font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:text-muted-foreground [&_svg]:size-4";

fn aria_current_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("page");
    }
    None
}

const ROOM_REM: f64 = 43.0;

fn menu_side_of(is_narrow: bool) -> Side {
    if is_narrow {
        return Side::Top;
    }
    Side::Right
}

#[component]
pub fn UserMenu06() -> impl IntoView {
    let current = RwSignal::new(ROWS[1].label);
    let room = NodeRef::<Div>::new();
    let is_narrow = use_is_narrow(room, ROOM_REM);
    let rows = ROWS.iter().map(move |row| {
        let is_current = move || current.get() == row.label;
        view! {
            <button
                type="button"
                class=NAV_ROW
                aria-current=move || aria_current_of(is_current())
                on:click=move |_| current.set(row.label)
            >
                {(row.icon)(IconProps::builder().build())}
                {row.label}
            </button>
        }
    });
    view! {
        <div node_ref=room class="flex w-full justify-center">
            <div class=PANEL>
                <nav aria-label="Halden" class="flex flex-1 flex-col gap-px">
                    {rows.collect_view()}
                </nav>
                <DropdownMenu>
                    <DropdownMenuTrigger class=FACE_TRIGGER>
                        <Face name="Ilan Brook" hint="ilan@halden.example" />
                        <EllipsisIcon class=FACE_CHEVRON />
                    </DropdownMenuTrigger>
                    {move || view! {
                        <DropdownMenuContent
                            side=menu_side_of(is_narrow.get())
                            align=Align::End
                            side_offset=14.0
                            class="w-52"
                        >
                            <DropdownMenuItem on_click=notice("Your profile would open here")>
                                <UserIcon />
                                "Profile"
                            </DropdownMenuItem>
                            <DropdownMenuItem on_click=notice("Billing would open here")>
                                <CreditCardIcon />
                                "Billing"
                            </DropdownMenuItem>
                            <DropdownMenuItem on_click=notice("The preferences would open here")>
                                <SlidersIcon />
                                "Preferences"
                            </DropdownMenuItem>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem on_click=notice("You would be signed out here")>
                                <LogOutIcon />
                                "Sign out"
                            </DropdownMenuItem>
                        </DropdownMenuContent>
                    }}
                </DropdownMenu>
            </div>
        </div>
    }
}

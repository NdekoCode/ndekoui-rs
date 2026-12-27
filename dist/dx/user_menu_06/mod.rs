use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ChartBarIcon, CreditCardIcon, EllipsisIcon, Icon, IconProps, InboxIcon, LogOutIcon,
    PackageIcon, SlidersIcon, UserIcon, UsersIcon,
};
use ndekoui_dioxus::position::{Align, Side};

use crate::components::use_is_narrow::use_is_narrow;
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::user_menu_06::parts::face::{FACE_CHEVRON, FACE_TRIGGER, Face, notice};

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
pub fn UserMenu06() -> Element {
    let mut current = use_signal(|| ROWS[1].label);
    let room = use_is_narrow(ROOM_REM);
    let side = menu_side_of(room.is_narrow());
    rsx! {
        div {
            "data-ndekoui-narrow": room.mark(),
            onmounted: move |event| room.on_mounted(event),
            class: "flex w-full justify-center",
            div { class: PANEL,
                nav { aria_label: "Halden", class: "flex flex-1 flex-col gap-px",
                    for row in ROWS.iter() {
                        button {
                            key: "{row.label}",
                            r#type: "button",
                            class: NAV_ROW,
                            aria_current: aria_current_of(current() == row.label),
                            onclick: move |_| current.set(row.label),
                            {(row.icon)(IconProps::default())}
                            "{row.label}"
                        }
                    }
                }
                DropdownMenu {
                    DropdownMenuTrigger { class: FACE_TRIGGER,
                        Face { name: "Ilan Brook", hint: "ilan@halden.example" }
                        EllipsisIcon { class: FACE_CHEVRON }
                    }
                    DropdownMenuContent { side, align: Align::End, side_offset: 14.0, class: "w-52",
                        DropdownMenuItem { onclick: notice("Your profile would open here"),
                            UserIcon {}
                            "Profile"
                        }
                        DropdownMenuItem { onclick: notice("Billing would open here"),
                            CreditCardIcon {}
                            "Billing"
                        }
                        DropdownMenuItem { onclick: notice("The preferences would open here"),
                            SlidersIcon {}
                            "Preferences"
                        }
                        DropdownMenuSeparator {}
                        DropdownMenuItem { onclick: notice("You would be signed out here"),
                            LogOutIcon {}
                            "Sign out"
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

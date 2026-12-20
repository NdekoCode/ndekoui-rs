use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CompassIcon, FeatherIcon, HouseIcon, PlusIcon, SearchIcon};

use crate::components::button::Button;

use self::parts::mobile_nav::{MobileNav, MobileNavLinks};
use self::parts::nav_links::{NavLinkDisplay, NavLinkItem, NavLinks};
use self::parts::notification_menu::NotificationMenu;
use self::parts::team_switcher::TeamSwitcher;
use self::parts::use_active_link::use_active_link;
use self::parts::user_menu::UserMenu;

const TEAMS: [&str; 3] = ["Acme Inc.", "Lumen Labs", "Junon"];

const LINKS: [NavLinkItem; 4] = [
    NavLinkItem {
        href: "#",
        label: "Dashboard",
        icon: Some(HouseIcon),
    },
    NavLinkItem {
        href: "#",
        label: "Explore",
        icon: Some(CompassIcon),
    },
    NavLinkItem {
        href: "#",
        label: "Write",
        icon: Some(FeatherIcon),
    },
    NavLinkItem {
        href: "#",
        label: "Search",
        icon: Some(SearchIcon),
    },
];

/// A team switcher, centred icon links named by a gliding tooltip, then a
/// post button, notifications and the account.
#[component]
pub fn Navbar14() -> Element {
    let (active_label, navigate) = use_active_link("");
    rsx! {
        header { class: "hairline-b border-border px-4 md:px-6",
            div { class: "flex h-16 items-center justify-between gap-2 sm:gap-4",
                div { class: "flex flex-1 items-center gap-2",
                    MobileNav { class: "w-48",
                        MobileNavLinks {
                            links: &LINKS,
                            active_label: active_label(),
                            on_navigate: navigate,
                            shows_icons: true,
                        }
                    }
                    TeamSwitcher { teams: &TEAMS, default_team: TEAMS[0] }
                }
                NavLinks {
                    links: &LINKS,
                    active_label: active_label(),
                    on_navigate: navigate,
                    display: NavLinkDisplay::Icon,
                    class: "max-md:hidden",
                }
                div { class: "flex flex-1 items-center justify-end gap-2 sm:gap-4",
                    Button { class: "max-sm:aspect-square max-sm:px-0",
                        PlusIcon { class: "opacity-60" }
                        span { class: "max-sm:sr-only", "Post" }
                    }
                    NotificationMenu {}
                    UserMenu {}
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

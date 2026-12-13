use leptos::prelude::*;
use ndekoui_leptos::icons::{CompassIcon, FeatherIcon, HouseIcon, PlusIcon, SearchIcon};

use crate::components::ui::button::Button;

use super::parts::mobile_nav::{MobileNav, MobileNavLinks};
use super::parts::nav_links::{NavLinkDisplay, NavLinkItem, NavLinks};
use super::parts::notification_menu::NotificationMenu;
use super::parts::team_switcher::TeamSwitcher;
use super::parts::use_active_link::use_active_link;
use super::parts::user_menu::UserMenu;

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
pub fn Navbar14() -> impl IntoView {
    let (active_label, navigate) = use_active_link("");
    view! {
        <header class="hairline-b border-border px-4 md:px-6">
            <div class="flex h-16 items-center justify-between gap-2 sm:gap-4">
                <div class="flex flex-1 items-center gap-2">
                    <MobileNav class="w-48">
                        <MobileNavLinks
                            links=&LINKS
                            active_label=active_label
                            on_navigate=navigate
                            shows_icons=true
                        />
                    </MobileNav>
                    <TeamSwitcher teams=&TEAMS default_team=TEAMS[0] />
                </div>
                <NavLinks
                    links=&LINKS
                    active_label=active_label
                    on_navigate=navigate
                    display=NavLinkDisplay::Icon
                    class="max-md:hidden"
                />
                <div class="flex flex-1 items-center justify-end gap-2 sm:gap-4">
                    <Button class="max-sm:aspect-square max-sm:px-0">
                        <PlusIcon class="opacity-60" />
                        <span class="max-sm:sr-only">"Post"</span>
                    </Button>
                    <NotificationMenu />
                    <UserMenu />
                </div>
            </div>
        </header>
    }
}

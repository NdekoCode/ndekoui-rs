use leptos::prelude::*;
use ndekoui_leptos::icons::{HouseIcon, InboxIcon, ZapIcon};

use super::parts::expandable_search::ExpandableSearch;
use super::parts::logo::LogoLink;
use super::parts::mobile_nav::{MobileNav, MobileNavLinks};
use super::parts::nav_links::{NavLinkDisplay, NavLinkItem, NavLinks};
use super::parts::use_active_link::use_active_link;

const LINKS: [NavLinkItem; 3] = [
    NavLinkItem {
        href: "#",
        label: "Home",
        icon: Some(HouseIcon),
    },
    NavLinkItem {
        href: "#",
        label: "Inbox",
        icon: Some(InboxIcon),
    },
    NavLinkItem {
        href: "#",
        label: "Insights",
        icon: Some(ZapIcon),
    },
];

/// The logo, centred links with icons and a search that widens from its
/// button.
#[component]
pub fn Navbar11() -> impl IntoView {
    let (active_label, navigate) = use_active_link("Home");
    view! {
        <header class="hairline-b border-border px-4 md:px-6">
            <div class="flex h-16 items-center justify-between gap-4">
                <div class="flex flex-1 items-center gap-2">
                    <MobileNav class="w-40">
                        <MobileNavLinks
                            links=&LINKS
                            active_label=active_label
                            on_navigate=navigate
                            shows_icons=true
                        />
                    </MobileNav>
                    <LogoLink />
                </div>
                <NavLinks
                    links=&LINKS
                    active_label=active_label
                    on_navigate=navigate
                    display=NavLinkDisplay::IconLabel
                    class="max-md:hidden"
                />
                <div class="flex flex-1 items-center justify-end gap-2">
                    <ExpandableSearch />
                </div>
            </div>
        </header>
    }
}

use leptos::prelude::*;
use ndekoui_leptos::icons::{HouseIcon, InboxIcon, SparklesIcon, ZapIcon};

use crate::components::ui::button::Button;

use super::parts::logo::LogoLink;
use super::parts::mobile_nav::{MobileNav, MobileNavLinks};
use super::parts::nav_links::{NavLinkDisplay, NavLinkItem, NavLinks};
use super::parts::use_active_link::use_active_link;
use super::parts::user_menu::UserMenu;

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

/// Links with icons, the logo in the middle, the account and an upgrade
/// button.
#[component]
pub fn Navbar12() -> impl IntoView {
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
                    <NavLinks
                        links=&LINKS
                        active_label=active_label
                        on_navigate=navigate
                        display=NavLinkDisplay::IconLabel
                        class="max-md:hidden"
                    />
                </div>
                <LogoLink />
                <div class="flex flex-1 items-center justify-end gap-4">
                    <UserMenu />
                    <Button class="sm:aspect-square sm:px-0">
                        <SparklesIcon class="opacity-60" />
                        <span class="sm:sr-only">"Upgrade"</span>
                    </Button>
                </div>
            </div>
        </header>
    }
}

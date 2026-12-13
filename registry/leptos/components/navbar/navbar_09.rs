use leptos::prelude::*;
use ndekoui_leptos::icons::{HashIcon, HouseIcon, MailIcon, UsersRoundIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::expandable_search::ExpandableSearch;
use super::parts::logo::LogoLink;
use super::parts::mobile_nav::{MobileNav, MobileNavLinks};
use super::parts::nav_links::{NavLinkDisplay, NavLinkItem, NavLinks};
use super::parts::notification_menu::NotificationMenu;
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
        label: "Channels",
        icon: Some(HashIcon),
    },
    NavLinkItem {
        href: "#",
        label: "Groups",
        icon: Some(UsersRoundIcon),
    },
];

/// The logo and a search that widens from its button, centred icon links
/// named by a gliding tooltip, then messages, notifications and the
/// account.
#[component]
pub fn Navbar09() -> impl IntoView {
    let (active_label, navigate) = use_active_link("");
    view! {
        <header class="hairline-b border-border px-4 md:px-6">
            <div class="flex h-16 items-center justify-between gap-4">
                <div class="flex flex-1 items-center gap-2">
                    <MobileNav class="w-48">
                        <MobileNavLinks
                            links=&LINKS
                            active_label=active_label
                            on_navigate=navigate
                            shows_icons=true
                        />
                    </MobileNav>
                    <div class="flex items-center gap-6">
                        <LogoLink />
                        <ExpandableSearch />
                    </div>
                </div>
                <NavLinks
                    links=&LINKS
                    active_label=active_label
                    on_navigate=navigate
                    display=NavLinkDisplay::Icon
                    class="max-md:hidden"
                />
                <div class="flex flex-1 items-center justify-end gap-4">
                    <div class="flex items-center gap-1">
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Icon
                            attr:aria-label="Open messages, new messages"
                            class="text-muted-foreground"
                        >
                            <MailIcon />
                            <span
                                aria-hidden="true"
                                class="bg-primary absolute top-1.5 right-1.5 size-1.5 rounded-full"
                            ></span>
                        </Button>
                        <NotificationMenu />
                    </div>
                    <UserMenu />
                </div>
            </div>
        </header>
    }
}

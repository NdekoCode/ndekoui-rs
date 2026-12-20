use dioxus::prelude::*;
use ndekoui_dioxus::icons::{HashIcon, HouseIcon, MailIcon, UsersRoundIcon};

use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::expandable_search::ExpandableSearch;
use self::parts::logo::LogoLink;
use self::parts::mobile_nav::{MobileNav, MobileNavLinks};
use self::parts::nav_links::{NavLinkDisplay, NavLinkItem, NavLinks};
use self::parts::notification_menu::NotificationMenu;
use self::parts::use_active_link::use_active_link;
use self::parts::user_menu::UserMenu;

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
pub fn Navbar09() -> Element {
    let (active_label, navigate) = use_active_link("");
    rsx! {
        header { class: "hairline-b border-border px-4 md:px-6",
            div { class: "flex h-16 items-center justify-between gap-4",
                div { class: "flex flex-1 items-center gap-2",
                    MobileNav { class: "w-48",
                        MobileNavLinks {
                            links: &LINKS,
                            active_label: active_label(),
                            on_navigate: navigate,
                            shows_icons: true,
                        }
                    }
                    div { class: "flex items-center gap-6",
                        LogoLink {}
                        ExpandableSearch {}
                    }
                }
                NavLinks {
                    links: &LINKS,
                    active_label: active_label(),
                    on_navigate: navigate,
                    display: NavLinkDisplay::Icon,
                    class: "max-md:hidden",
                }
                div { class: "flex flex-1 items-center justify-end gap-4",
                    div { class: "flex items-center gap-1",
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Icon,
                            aria_label: "Open messages, new messages",
                            class: "text-muted-foreground",
                            MailIcon {}
                            span {
                                "aria-hidden": "true",
                                class: "bg-primary absolute top-1.5 right-1.5 size-1.5 rounded-full",
                            }
                        }
                        NotificationMenu {}
                    }
                    UserMenu {}
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

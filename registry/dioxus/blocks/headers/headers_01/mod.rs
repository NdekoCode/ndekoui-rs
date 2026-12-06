pub mod brand_mark;
pub mod data;
pub mod desktop_nav;
pub mod mobile_menu;

use dioxus::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::collapsible::Collapsible;

use self::brand_mark::LoomboardMark;
use self::desktop_nav::DesktopNav;
use self::mobile_menu::{MobileMenuPanel, MobileMenuTrigger};

/// A marketing navbar whose menu panel resizes and slides between Product,
/// Solutions and Resources, with an expanding menu on phones.
#[component]
pub fn Headers01() -> Element {
    let mut is_open = use_signal(|| false);
    let open = is_open();
    let is_open_2 = is_open();
    let close_menu = move |_| is_open.set(false);
    rsx! {
        header { class: "px-4 sm:px-6 lg:px-8",
            Collapsible {
                open,
                on_open_change: move |value: bool| is_open.set(value),
                class: "mx-auto max-w-6xl",
                div { class: "flex h-16 items-center gap-6",
                    a {
                        href: "#",
                        class: "focus-visible:ring-ring/25 flex items-center gap-2 rounded-md text-sm font-semibold outline-none focus-visible:ring-[3px]",
                        LoomboardMark {
                        }
                        "Loomboard"
                    }
                    DesktopNav {
                    }
                    div { class: "ms-auto hidden items-center gap-1 md:flex",
                        Button { variant: ButtonVariant::Ghost, href: "#", "Sign in" }
                        Button { href: "#", "Start free" }
                    }
                    div { class: "ms-auto md:hidden",
                        MobileMenuTrigger { is_open: is_open_2 }
                    }
                }
                MobileMenuPanel { on_navigate: close_menu }
            }
        }
    }
}

pub mod brand_mark;
pub mod data;
pub mod mobile_sheet;
pub mod nav_links;

use dioxus::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

use self::brand_mark::FernpostMark;
use self::data::{DEFAULT_LINK_ID, NAV_LINKS};
use self::mobile_sheet::MobileSheet;
use self::nav_links::NavLinks;

/// A floating pill navbar: a soft highlight glides between its links under
/// the pointer, and on phones the links move into a sheet from the right.
#[component]
pub fn Headers02() -> Element {
    let mut current_id = use_signal(|| DEFAULT_LINK_ID);
    let current = current_id();
    rsx! {
        header { class: "px-4 pt-4 sm:px-6",
            div { class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] mx-auto flex h-14 max-w-4xl items-center gap-3 rounded-full ps-4 pe-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                a {
                    href: "#",
                    class: "focus-visible:ring-ring/25 flex items-center gap-2 rounded-full text-sm font-semibold outline-none focus-visible:ring-[3px]",
                    FernpostMark {}
                    "Fernpost"
                }
                div { class: "flex flex-1 justify-center",
                    NavLinks {
                        links: NAV_LINKS,
                        current_id: current,
                        on_navigate: move |id: &'static str| current_id.set(id),
                    }
                }
                div { class: "flex items-center gap-1",
                    Button {
                        variant: ButtonVariant::Ghost,
                        class: "hidden md:inline-flex",
                        href: "#",
                        "Sign in"
                    }
                    Button { href: "#", "Start writing" }
                    MobileSheet {
                        links: NAV_LINKS,
                        current_id: current,
                        on_navigate: move |id: &'static str| current_id.set(id),
                    }
                }
            }
        }
    }
}

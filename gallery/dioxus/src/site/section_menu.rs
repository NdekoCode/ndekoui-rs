use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::MenuIcon;
use ndekoui_dioxus::menu::MenuLinkItem;

use super::library_card::{LIBRARY_CARD, LibraryCardBody};
use super::navigation::{GUIDE_SECTIONS, LIBRARY_SECTIONS, aria_current_of, is_current_section};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuTrigger,
};

// NOTE: the theme button sits between the menu button and the page edge. The panel runs past it, so its two margins match.
const PAGE_EDGE_OFFSET: f64 = -32.0;

const PANEL_GAP: f64 = 14.0;

const GUIDE_LINK: &str = "aria-[current=page]:text-primary-ink data-highlighted:bg-foreground/[0.06] flex h-11 items-center justify-center rounded-lg text-[13px] font-medium outline-none transition-colors";

#[component]
pub fn SectionMenu(path: String) -> Element {
    let button = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&button, "md:hidden"]);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger_class, aria_label: "Open the sections menu", MenuIcon {} }
            DropdownMenuContent {
                align: Align::End,
                align_offset: PAGE_EDGE_OFFSET,
                side_offset: PANEL_GAP,
                class: "w-[calc(100vw-2rem)] max-w-md rounded-xl p-1.5",
                div { class: "grid grid-cols-2 gap-1.5",
                    for section in LIBRARY_SECTIONS {
                        MenuLinkItem {
                            key: "{section.href}",
                            href: section.href,
                            class: LIBRARY_CARD,
                            aria_current: aria_current_of(&path, section.href),
                            LibraryCardBody {
                                section,
                                is_current: is_current_section(&path, section.href),
                            }
                        }
                    }
                }
                div { class: "mt-1.5 grid grid-cols-3 gap-1.5",
                    for link in GUIDE_SECTIONS {
                        MenuLinkItem {
                            key: "{link.href}",
                            href: link.href,
                            class: GUIDE_LINK,
                            aria_current: aria_current_of(&path, link.href),
                            {link.label}
                        }
                    }
                }
            }
        }
    }
}

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronsLeftIcon, ChevronsRightIcon};

use crate::components::sidebar_02::parts::demo::{BrandRow, DemoFrame, PageButton, PageView};
use crate::components::sidebar_02::parts::pages::{page_of, pages_of};
use crate::components::kbd::{Kbd, KbdGroup};
use crate::components::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarCollapsible, SidebarContent, SidebarFooter, SidebarGroup,
    SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuButton, SidebarMenuItem, SidebarProvider,
    SidebarRail, use_sidebar,
};

const MAIN: [&str; 6] = ["inbox", "tasks", "orders", "customers", "reports", "files"];

fn fold_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Collapse";
    }
    "Expand"
}

#[component]
fn FoldButton() -> Element {
    let sidebar = use_sidebar();
    let is_open = sidebar.is_open();
    let label = fold_label_of(is_open);
    rsx! {
        SidebarMenuItem {
            SidebarMenuButton {
                tooltip: label,
                aria_expanded: is_open,
                onclick: move |_| sidebar.toggle(),
                if is_open {
                    ChevronsLeftIcon {}
                } else {
                    ChevronsRightIcon {}
                }
                span { class: "min-w-0 flex-1 truncate", "{label}" }
                KbdGroup {
                    Kbd { "Ctrl" }
                    Kbd { "B" }
                }
            }
        }
    }
}

#[component]
pub fn Sidebar02() -> Element {
    let active = use_signal(|| "orders".to_string());
    let mut is_open = use_signal(|| true);
    rsx! {
        DemoFrame {
            SidebarProvider {
                contained: true,
                breakpoint: SidebarBreakpoint::Compact,
                open: is_open(),
                on_open_change: move |next: bool| is_open.set(next),
                class: "h-full",
                Sidebar { collapsible: SidebarCollapsible::Icon, label: "Halden navigation",
                    SidebarHeader {
                        BrandRow { name: "Halden" }
                    }
                    SidebarContent {
                        SidebarGroup {
                            SidebarMenu {
                                for page in pages_of(&MAIN) {
                                    PageButton { key: "{page.id}", page, active }
                                }
                            }
                        }
                    }
                    SidebarFooter {
                        SidebarMenu {
                            FoldButton {}
                        }
                    }
                    SidebarRail {}
                }
                SidebarInset {
                    PageView { page: page_of(&active()) }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

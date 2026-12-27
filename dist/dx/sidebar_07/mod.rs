use dioxus::prelude::*;
use ndekoui_dioxus::icons::SearchIcon;

use crate::components::sidebar_07::parts::demo::{BrandRow, DemoFrame, PageButton, PageView, glyph};
use crate::components::sidebar_07::parts::pages::{PAGES, page_of, pages_of};
use crate::components::command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use crate::components::kbd::{Kbd, KbdGroup};
use crate::components::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarGroup, SidebarGroupLabel, SidebarHeader,
    SidebarInset, SidebarMenu, SidebarProvider, SidebarVariant,
};

const MAIN: [&str; 5] = ["inbox", "tasks", "calendar", "orders", "customers"];

const SEARCH_BUTTON: &str = "bg-foreground/[0.04] text-muted-foreground hover:bg-foreground/[0.07] focus-visible:ring-ring/25 flex h-8 w-full items-center gap-2 rounded-md px-2 text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const MAX_RECENT: usize = 3;

fn with_recent(recent: &[&'static str], id: &'static str) -> Vec<&'static str> {
    let mut next = recent.to_vec();
    if MAIN.contains(&id) {
        return next;
    }
    next.retain(|recent_id| *recent_id != id);
    next.insert(0, id);
    next.truncate(MAX_RECENT);
    next
}

fn is_search_shortcut(event: &KeyboardEvent) -> bool {
    let key = event.key().to_string();
    let is_key = key.to_lowercase() == "k";
    let modifiers = event.modifiers();
    let has_command = modifiers.meta() || modifiers.ctrl();
    is_key && has_command
}

#[component]
pub fn Sidebar07() -> Element {
    let mut active = use_signal(|| "calendar".to_string());
    let mut is_searching = use_signal(|| false);
    let mut recent = use_signal(|| vec!["reports", "files"]);
    let mut open_page = move |id: &'static str| {
        let next = with_recent(&recent.peek(), id);
        recent.set(next);
        active.set(id.to_string());
        is_searching.set(false);
    };
    let follow_shortcut = move |event: KeyboardEvent| {
        if !is_search_shortcut(&event) {
            return;
        }
        event.prevent_default();
        is_searching.set(true);
    };
    rsx! {
        DemoFrame {
            div { class: "bg-foreground/[0.03] h-full", onkeydown: follow_shortcut,
                SidebarProvider { contained: true, breakpoint: SidebarBreakpoint::Compact, class: "h-full",
                    Sidebar { variant: SidebarVariant::Floating, label: "Halden navigation",
                        SidebarHeader {
                            BrandRow { name: "Halden" }
                            button {
                                r#type: "button",
                                class: SEARCH_BUTTON,
                                aria_haspopup: "dialog",
                                onclick: move |_| is_searching.set(true),
                                SearchIcon { class: "size-4 shrink-0" }
                                span { class: "min-w-0 flex-1 truncate text-left", "Search" }
                                KbdGroup {
                                    Kbd { "Ctrl" }
                                    Kbd { "K" }
                                }
                            }
                        }
                        SidebarContent {
                            SidebarGroup {
                                SidebarMenu {
                                    for page in pages_of(&MAIN) {
                                        PageButton { key: "{page.id}", page, active }
                                    }
                                }
                            }
                            SidebarGroup {
                                SidebarGroupLabel { "Found lately" }
                                SidebarMenu {
                                    for page in pages_of(&recent.read()) {
                                        PageButton { key: "{page.id}", page, active }
                                    }
                                }
                            }
                        }
                    }
                    SidebarInset { class: "bg-transparent",
                        PageView { page: page_of(&active()) }
                    }
                }
            }
            CommandDialog {
                open: is_searching(),
                on_open_change: move |next: bool| is_searching.set(next),
                title: "Search Halden",
                description: "Find a page and open it.",
                CommandInput { placeholder: "Search pages", aria_label: "Search pages" }
                CommandList {
                    CommandEmpty { "No page has that name" }
                    CommandGroup { heading: "Pages",
                        for page in PAGES.iter() {
                            CommandItem {
                                key: "{page.id}",
                                value: page.label,
                                on_select: move |_: String| open_page(page.id),
                                {glyph(page.icon)}
                                "{page.label}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

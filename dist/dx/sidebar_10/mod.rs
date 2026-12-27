use dioxus::prelude::*;
use ndekoui_dioxus::icons::StarIcon;

use crate::components::motion_reorder_list::ReorderList;
use crate::components::sidebar_10::parts::demo::{BrandRow, DemoFrame, PageView, glyph};
use crate::components::sidebar_10::parts::pages::{PAGES, Page, page_of};
use crate::components::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarGroup, SidebarGroupLabel, SidebarHeader,
    SidebarInset, SidebarMenu, SidebarMenuAction, SidebarMenuButton, SidebarMenuItem,
    SidebarProvider,
};

const FIRST_FAVOURITES: [&str; 3] = ["orders", "customers", "reports"];

const FAVOURITE: &str = "focus-visible:ring-ring/25 flex h-7 w-full min-w-0 items-center gap-2 rounded-md px-1 text-left text-[13px] font-medium outline-none focus-visible:ring-[3px] [&_svg]:text-muted-foreground [&_svg]:size-4 [&_svg]:shrink-0";

const NO_FAVOURITE: &str = "text-muted-foreground bg-foreground/[0.03] rounded-lg px-3 py-4 text-center text-xs text-balance";

fn star_class_of(is_starred: bool) -> &'static str {
    if is_starred {
        return "text-warning-foreground fill-current";
    }
    "text-muted-foreground"
}

fn star_label_of(is_starred: bool) -> &'static str {
    if is_starred {
        return "Remove from favourites";
    }
    "Add to favourites"
}

fn toggled(favourites: &[String], id: &str) -> Vec<String> {
    let is_starred = favourites.iter().any(|favourite| favourite == id);
    let mut next = favourites.to_vec();
    if is_starred {
        next.retain(|favourite| favourite != id);
        return next;
    }
    next.push(id.to_string());
    next
}

#[component]
fn PageRow(
    page: &'static Page,
    active: Signal<String>,
    favourites: Signal<Vec<String>>,
) -> Element {
    let mut active = active;
    let mut favourites = favourites;
    let is_starred = favourites.read().iter().any(|id| id == page.id);
    rsx! {
        SidebarMenuItem {
            SidebarMenuButton {
                is_active: active() == page.id,
                onclick: move |_| active.set(page.id.to_string()),
                {glyph(page.icon)}
                span { class: "min-w-0 flex-1 truncate", "{page.label}" }
            }
            SidebarMenuAction {
                label: "{star_label_of(is_starred)}: {page.label}",
                shows_on_hover: !is_starred,
                pressed: is_starred,
                onclick: move |_| {
                    let next = toggled(&favourites.peek(), page.id);
                    favourites.set(next);
                },
                StarIcon { class: star_class_of(is_starred) }
            }
        }
    }
}

#[component]
pub fn Sidebar10() -> Element {
    let mut active = use_signal(|| "customers".to_string());
    let mut favourites = use_signal(|| FIRST_FAVOURITES.map(String::from).to_vec());
    let has_favourites = !favourites.read().is_empty();
    let get_key = use_callback(|id: String| id);
    let get_label = use_callback(|id: String| page_of(&id).label.to_string());
    let render_item = use_callback(move |id: String| {
        let page = page_of(&id);
        rsx! {
            button {
                r#type: "button",
                class: FAVOURITE,
                onclick: move |_| active.set(id.clone()),
                {glyph(page.icon)}
                span { class: "min-w-0 flex-1 truncate", "{page.label}" }
            }
        }
    });
    rsx! {
        DemoFrame {
            SidebarProvider { contained: true, breakpoint: SidebarBreakpoint::Compact, class: "h-full",
                Sidebar { label: "Halden navigation", width: "17rem",
                    SidebarHeader {
                        BrandRow { name: "Halden" }
                    }
                    SidebarContent {
                        SidebarGroup {
                            SidebarGroupLabel { "Favourites" }
                            if has_favourites {
                                ReorderList {
                                    items: favourites(),
                                    on_reorder: move |next: Vec<String>| favourites.set(next),
                                    get_key,
                                    get_label,
                                    render_item,
                                    class: "gap-1",
                                    aria_label: "Favourites",
                                }
                            } else {
                                p { class: NO_FAVOURITE, "Star a page below to keep it at hand" }
                            }
                        }
                        SidebarGroup {
                            SidebarGroupLabel { "All pages" }
                            SidebarMenu {
                                for page in PAGES.iter() {
                                    PageRow { key: "{page.id}", page, active, favourites }
                                }
                            }
                        }
                    }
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

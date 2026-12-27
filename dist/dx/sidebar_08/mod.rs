use dioxus::prelude::*;
use ndekoui_dioxus::icons::{LifeBuoyIcon, LinkIcon, PlusIcon, StarIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::sidebar_08::parts::demo::{BrandRow, DemoFrame, PageButton, RecordList};
use crate::components::sidebar_08::parts::pages::{Page, page_of, pages_of};
use crate::components::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarCollapsible, SidebarContent, SidebarFooter, SidebarGroup,
    SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuButton, SidebarMenuItem, SidebarProvider,
    SidebarTrigger, SidebarVariant,
};

const MAIN: [&str; 5] = ["orders", "invoices", "customers", "reports", "files"];

const HEADER: &str = "flex h-12 shrink-0 items-center gap-2 px-3";

const HEADING: &str = "flex flex-wrap items-end justify-between gap-3 px-5 pt-2 pb-4";

fn star_class_of(is_starred: bool) -> &'static str {
    if is_starred {
        return "text-warning-foreground fill-current";
    }
    "text-muted-foreground"
}

fn star_label_of(is_starred: bool) -> &'static str {
    if is_starred {
        return "Remove this page from favourites";
    }
    "Add this page to favourites"
}

fn toggled(starred: &[String], id: &str) -> Vec<String> {
    let is_starred = starred.iter().any(|starred_id| starred_id == id);
    let mut next = starred.to_vec();
    if is_starred {
        next.retain(|starred_id| starred_id != id);
        return next;
    }
    next.push(id.to_string());
    next
}

#[component]
fn PageHeader(page: &'static Page, starred: Signal<Vec<String>>) -> Element {
    let mut starred = starred;
    let is_starred = starred.read().iter().any(|id| id == page.id);
    rsx! {
        header { class: HEADER,
            SidebarTrigger {}
            Breadcrumb {
                BreadcrumbList { class: "flex-nowrap",
                    BreadcrumbItem { class: "hidden sm:flex", "Halden" }
                    BreadcrumbSeparator { class: "hidden sm:flex" }
                    BreadcrumbItem {
                        BreadcrumbPage { "{page.label}" }
                    }
                }
            }
            div { class: "ml-auto flex items-center gap-1",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: star_label_of(is_starred),
                    aria_pressed: is_starred.to_string(),
                    onclick: move |_| {
                        let next = toggled(&starred.peek(), page.id);
                        starred.set(next);
                    },
                    StarIcon { class: star_class_of(is_starred) }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    class: "text-muted-foreground",
                    aria_label: "Copy a link to this page",
                    onclick: move |_| {
                        toast::success("Link copied", ToastOptions::new());
                    },
                    LinkIcon {}
                }
            }
        }
    }
}

#[component]
pub fn Sidebar08() -> Element {
    let active = use_signal(|| "invoices".to_string());
    let starred = use_signal(|| vec!["invoices".to_string()]);
    let page = page_of(&active());
    rsx! {
        DemoFrame {
            SidebarProvider { contained: true, breakpoint: SidebarBreakpoint::Compact, class: "h-full",
                Sidebar {
                    variant: SidebarVariant::Inset,
                    collapsible: SidebarCollapsible::Icon,
                    label: "Halden navigation",
                    SidebarHeader {
                        BrandRow { name: "Halden" }
                    }
                    SidebarContent {
                        SidebarGroup {
                            SidebarMenu {
                                for option in pages_of(&MAIN) {
                                    PageButton { key: "{option.id}", page: option, active }
                                }
                            }
                        }
                    }
                    SidebarFooter {
                        SidebarMenu {
                            SidebarMenuItem {
                                SidebarMenuButton { href: "#", tooltip: "Help center",
                                    LifeBuoyIcon {}
                                    span { class: "min-w-0 flex-1 truncate", "Help center" }
                                }
                            }
                        }
                    }
                }
                SidebarInset {
                    PageHeader { page, starred }
                    div { class: HEADING,
                        div { class: "flex min-w-0 flex-col gap-1",
                            h2 { class: "text-lg leading-tight font-semibold", "{page.label}" }
                            p { class: "text-muted-foreground text-[13px]", "{page.summary}" }
                        }
                        Button {
                            onclick: move |_| {
                                toast::message("The new entry form would open here", ToastOptions::new());
                            },
                            PlusIcon {}
                            "New"
                        }
                    }
                    div { class: "min-h-0 flex-1 overflow-y-auto px-5 pb-5",
                        RecordList { records: page.records }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

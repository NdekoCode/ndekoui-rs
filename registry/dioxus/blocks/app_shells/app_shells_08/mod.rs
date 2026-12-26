pub mod bottom_bar;
pub mod data;
pub mod glyphs;
pub mod model;
pub mod top_bar;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{FolderIcon, IconProps};

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{
    Sidebar, SidebarContent, SidebarGroup, SidebarGroupLabel, SidebarInset, SidebarMenu,
    SidebarMenuButton, SidebarMenuItem, SidebarProvider,
};

use self::bottom_bar::BottomBar;
use self::data::Entry;
use self::glyphs::icon_of;
use self::model::{Page, Shell};
use self::top_bar::TopBar;

const TITLE: &str = "truncate text-[13px] font-medium transition-colors duration-150";

fn title_look_of(is_done: bool) -> &'static str {
    if is_done {
        return "text-muted-foreground line-through";
    }
    "text-foreground"
}

#[component]
fn EntryRow(entry: &'static Entry, shell: Signal<Shell>) -> Element {
    let mut shell = shell;
    let is_done = shell.read().is_done(entry.title);
    let is_task = entry.page == Page::Today;
    rsx! {
        li { class: "flex items-center gap-3 px-4 py-3 transition-colors duration-150 hover:bg-foreground/[0.02]",
            if is_task {
                Checkbox {
                    checked: is_done,
                    aria_label: "Done: {entry.title}",
                    on_checked_change: move |_: bool| shell.write().toggle_done(entry.title),
                }
            } else {
                span { "aria-hidden": "true", class: "text-muted-foreground [&_svg]:size-4",
                    {icon_of(entry.page)(IconProps::default())}
                }
            }
            div { class: "min-w-0 flex-1",
                p { class: cn(&[TITLE, title_look_of(is_done)]), "{entry.title}" }
                p { class: "text-muted-foreground truncate text-xs", "{entry.hint}" }
            }
            span { class: "text-muted-foreground shrink-0 text-xs tabular-nums", "{entry.meta}" }
        }
    }
}

#[component]
fn Rooms(shell: Signal<Shell>) -> Element {
    let mut shell = shell;
    let workspace = shell.read().workspace();
    let current = shell.read().room;
    rsx! {
        Sidebar { label: "Projects", width: "14rem",
            SidebarContent {
                SidebarGroup {
                    SidebarGroupLabel { "{workspace.name}" }
                    if workspace.rooms.is_empty() {
                        p { class: "text-muted-foreground px-2 py-1 text-xs", "No project here yet." }
                    }
                    SidebarMenu {
                        for room in workspace.rooms.iter().copied() {
                            SidebarMenuItem { key: "{room}",
                                SidebarMenuButton {
                                    is_active: current == Some(room),
                                    onclick: move |_| shell.write().open_room(room),
                                    FolderIcon {}
                                    span { class: "min-w-0 flex-1 truncate", "{room}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn AppShells08() -> Element {
    let shell = use_signal(Shell::new);
    let workspace = shell.read().workspace();
    let title = shell.read().title();
    let page = shell.read().page;
    let entries = shell.read().entries();
    let message = shell.read().spoken.clone();
    rsx! {
        div { class: "bg-background text-foreground h-dvh w-full overflow-hidden",
            SidebarProvider { class: "h-full flex-col",
                TopBar { shell }
                div { class: "flex min-h-0 flex-1",
                    Rooms { shell }
                    SidebarInset {
                        main { class: "mx-auto flex min-h-0 w-full max-w-2xl flex-1 flex-col gap-4 overflow-y-auto px-4 py-6",
                            div {
                                h1 { class: "text-xl font-semibold", "{title}" }
                                p { class: "text-muted-foreground text-[13px]", "{workspace.name}, {workspace.plan}" }
                            }
                            if entries.is_empty() {
                                EmptyState { title: "Nothing here yet", description: page.empty_hint() }
                            } else {
                                ul { class: "bg-card hairline-ring ring-border flex flex-col overflow-hidden rounded-xl py-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                                    for entry in entries {
                                        EntryRow { key: "{workspace.id}-{entry.title}", entry, shell }
                                    }
                                }
                            }
                        }
                    }
                }
                BottomBar { shell }
            }
            LiveRegion { message }
        }
    }
}

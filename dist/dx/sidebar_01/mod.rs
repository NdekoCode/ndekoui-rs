use dioxus::prelude::*;
use ndekoui_dioxus::icons::PlusIcon;

use crate::components::sidebar_01::parts::demo::{BrandRow, DemoFrame, PageBar, PageButton, PageView};
use crate::components::sidebar_01::parts::pages::{page_of, pages_of};
use crate::components::button::{Button, ButtonVariant};
use crate::components::live_region::LiveRegion;
use crate::components::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarGroup, SidebarGroupAction,
    SidebarGroupLabel, SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuButton,
    SidebarMenuItem, SidebarProvider,
};

const WORK: [&str; 3] = ["inbox", "tasks", "calendar"];

const RECORDS: [&str; 3] = ["customers", "invoices", "reports"];

const FIRST_PROJECTS: [&str; 2] = ["Autumn catalogue", "Store opening"];

const MAX_PROJECTS: usize = 6;

const UNREAD: u32 = 4;

const PROJECT_PREFIX: &str = "project:";

const EMPTY: &str = "flex flex-1 flex-col items-center justify-center gap-3 px-6 pb-12 text-center";

fn project_id_of(name: &str) -> String {
    format!("{PROJECT_PREFIX}{name}")
}

fn project_of(active: &str) -> Option<String> {
    let name = active.strip_prefix(PROJECT_PREFIX)?;
    Some(name.to_string())
}

fn next_project_name(projects: &[String]) -> String {
    let mut number = 1;
    loop {
        let name = format!("New project {number}");
        if !projects.contains(&name) {
            return name;
        }
        number += 1;
    }
}

fn count_for(id: &str, unread: u32) -> u32 {
    if id == "inbox" {
        return unread;
    }
    0
}

#[component]
fn PageGroup(
    label: &'static str,
    ids: Vec<&'static str>,
    active: Signal<String>,
    unread: u32,
) -> Element {
    rsx! {
        SidebarGroup {
            SidebarGroupLabel { "{label}" }
            SidebarMenu {
                for page in pages_of(&ids) {
                    PageButton { key: "{page.id}", page, active, count: count_for(page.id, unread) }
                }
            }
        }
    }
}

#[component]
fn ProjectButton(name: String, active: Signal<String>) -> Element {
    let mut active = active;
    let id = project_id_of(&name);
    let is_active = active() == id;
    rsx! {
        SidebarMenuItem {
            SidebarMenuButton {
                is_active,
                tooltip: name.clone(),
                onclick: move |_| active.set(id.clone()),
                MeshTile { seed: name.clone(), size: MeshTileSize::Sm, class: "size-4 rounded-[4px]" }
                span { class: "min-w-0 flex-1 truncate", "{name}" }
            }
        }
    }
}

#[component]
fn ProjectPane(name: String, on_remove: EventHandler<String>) -> Element {
    let removed = name.clone();
    rsx! {
        PageBar { title: name.clone() }
        div { class: EMPTY,
            MeshTile { seed: name.clone(), size: MeshTileSize::Lg }
            div { class: "flex flex-col gap-1",
                p { class: "text-sm font-medium", "Nothing in {name} yet" }
                p { class: "text-muted-foreground text-[13px]", "Tasks and files you add will show up here." }
            }
            Button {
                variant: ButtonVariant::Outline,
                onclick: move |_| on_remove.call(removed.clone()),
                "Remove project"
            }
        }
    }
}

#[component]
pub fn Sidebar01() -> Element {
    let mut active = use_signal(|| "tasks".to_string());
    let mut projects = use_signal(|| FIRST_PROJECTS.map(String::from).to_vec());
    let mut message = use_signal(String::new);
    let has_read_inbox = use_memo(move || active() == "inbox");
    let mut unread = use_signal(|| UNREAD);
    use_effect(move || {
        if has_read_inbox() {
            unread.set(0);
        }
    });
    let is_full = projects.read().len() >= MAX_PROJECTS;
    let open_project = project_of(&active());
    let add_project = move |_: MouseEvent| {
        if is_full {
            message.set("Six projects is the limit of this list".to_string());
            return;
        }
        let name = next_project_name(&projects.peek());
        projects.write().push(name.clone());
        active.set(project_id_of(&name));
        message.set(format!("{name} added"));
    };
    let remove_project = move |name: String| {
        projects.write().retain(|project| *project != name);
        active.set("tasks".to_string());
        message.set(format!("{name} removed"));
    };
    rsx! {
        DemoFrame {
            SidebarProvider { contained: true, breakpoint: SidebarBreakpoint::Compact, class: "h-full",
                Sidebar { label: "Halden navigation",
                    SidebarHeader {
                        BrandRow { name: "Halden" }
                    }
                    SidebarContent {
                        PageGroup { label: "Work", ids: WORK.to_vec(), active, unread: unread() }
                        PageGroup { label: "Records", ids: RECORDS.to_vec(), active, unread: 0 }
                        SidebarGroup {
                            SidebarGroupLabel { "Projects" }
                            SidebarGroupAction { label: "Add a project", onclick: add_project,
                                PlusIcon {}
                            }
                            SidebarMenu {
                                for name in projects() {
                                    ProjectButton { key: "{name}", name: name.clone(), active }
                                }
                            }
                        }
                    }
                }
                SidebarInset {
                    if let Some(name) = open_project {
                        ProjectPane { name, on_remove: remove_project }
                    } else {
                        PageView { page: page_of(&active()) }
                    }
                }
            }
            LiveRegion { message: message() }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

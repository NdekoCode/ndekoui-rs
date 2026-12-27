use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FileIcon, FileTextIcon, FolderIcon, ListCollapseIcon, SearchIcon};
use ndekoui_dioxus::tree::TreeItemInstance;
use ndekoui_dioxus::tree::{TreeConfig, TreeDataLoader, TreeState};
use std::rc::Rc;

use crate::components::sidebar_06::parts::demo::{DemoFrame, PageBar};
use crate::components::input::Input;
use crate::components::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarGroup, SidebarGroupAction,
    SidebarGroupLabel, SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuButton,
    SidebarMenuItem, SidebarProvider,
};
use crate::components::tree::{Tree, TreeItem, TreeItemLabel, use_tree};

#[derive(Debug)]
struct Node {
    path: &'static str,
    name: &'static str,
    size: &'static str,
    children: &'static [Node],
}

const fn file(path: &'static str, name: &'static str, size: &'static str) -> Node {
    Node {
        path,
        name,
        size,
        children: &[],
    }
}

const fn folder(path: &'static str, name: &'static str, children: &'static [Node]) -> Node {
    Node {
        path,
        name,
        size: "",
        children,
    }
}

static ROOT: Node = folder(
    "store",
    "store",
    &[
        folder(
            "store/src",
            "src",
            &[
                folder(
                    "store/src/pages",
                    "pages",
                    &[
                        file("store/src/pages/cart.rs", "cart.rs", "4 KB"),
                        file("store/src/pages/checkout.rs", "checkout.rs", "9 KB"),
                        file("store/src/pages/home.rs", "home.rs", "3 KB"),
                    ],
                ),
                folder(
                    "store/src/ui",
                    "ui",
                    &[
                        file("store/src/ui/button.rs", "button.rs", "2 KB"),
                        file("store/src/ui/price_tag.rs", "price_tag.rs", "1 KB"),
                    ],
                ),
                file("store/src/main.rs", "main.rs", "1 KB"),
            ],
        ),
        folder(
            "store/assets",
            "assets",
            &[
                file("store/assets/logo.svg", "logo.svg", "2 KB"),
                file("store/assets/theme.css", "theme.css", "6 KB"),
            ],
        ),
        file("store/Cargo.toml", "Cargo.toml", "1 KB"),
        file("store/README.md", "README.md", "2 KB"),
    ],
);

const OPEN_AT_START: [&str; 2] = ["store/src", "store/src/pages"];

type NodeItem = Option<&'static Node>;

fn find_node(node: &'static Node, path: &str) -> NodeItem {
    if node.path == path {
        return Some(node);
    }
    let mut children = node.children.iter();
    children.find_map(|child| find_node(child, path))
}

fn child_paths_of(path: &str) -> Vec<String> {
    let Some(node) = find_node(&ROOT, path) else {
        return Vec::new();
    };
    let paths = node.children.iter().map(|child| child.path.to_string());
    paths.collect()
}

fn collect_files(node: &'static Node, files: &mut Vec<&'static Node>) {
    if node.children.is_empty() {
        files.push(node);
        return;
    }
    for child in node.children {
        collect_files(child, files);
    }
}

fn files_matching(query: &str) -> Vec<&'static Node> {
    let mut files = Vec::new();
    collect_files(&ROOT, &mut files);
    let wanted = query.trim().to_lowercase();
    files.retain(|file| file.path.to_lowercase().contains(&wanted));
    files
}

fn folder_of(path: &'static str) -> &'static str {
    match path.rsplit_once('/') {
        Some((folder, _)) => folder,
        None => path,
    }
}

const FILTER: &str =
    "text-muted-foreground pointer-events-none absolute top-1/2 left-2 size-3.5 -translate-y-1/2";

const NO_FILE: &str = "text-muted-foreground px-2 py-6 text-center text-[13px]";

fn name_of(item: &NodeItem) -> String {
    let Some(node) = item else {
        return String::new();
    };
    node.name.to_string()
}

fn has_children(item: &NodeItem) -> bool {
    let Some(node) = item else {
        return false;
    };
    !node.children.is_empty()
}

fn tree_config(active: Signal<&'static str>) -> TreeConfig<NodeItem> {
    let get_item = |path: &str| find_node(&ROOT, path);
    let open_file = move |item: TreeItemInstance| {
        let Some(node) = find_node(&ROOT, &item.id()) else {
            return;
        };
        let is_file = node.children.is_empty();
        if is_file {
            let mut active = active;
            active.set(node.path);
        }
    };
    let data_loader = TreeDataLoader {
        get_item: Rc::new(get_item),
        get_children: Rc::new(child_paths_of),
    };
    TreeConfig {
        initial_state: TreeState::with_expanded(&OPEN_AT_START),
        root_item_id: ROOT.path.to_string(),
        get_item_name: Rc::new(name_of),
        is_item_folder: Rc::new(has_children),
        data_loader,
        on_primary_action: Some(Rc::new(open_file)),
    }
}

fn row_tint_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-foreground/[0.07]";
    }
    ""
}

#[component]
fn FileRow(item: TreeItemInstance, active: Signal<&'static str>) -> Element {
    let is_active = active() == item.id();
    let is_folder = item.is_folder();
    let name = item.name();
    rsx! {
        TreeItem { item,
            TreeItemLabel { class: row_tint_of(is_active),
                if is_folder {
                    FolderIcon { class: "text-muted-foreground size-4 shrink-0" }
                } else {
                    FileIcon { class: "text-muted-foreground size-4 shrink-0" }
                }
                span { class: "truncate", "{name}" }
            }
        }
    }
}

#[component]
fn FoundFiles(query: String, active: Signal<&'static str>) -> Element {
    let mut active = active;
    let files = files_matching(&query);
    if files.is_empty() {
        return rsx! {
            p { class: NO_FILE, "No file matches this filter" }
        };
    }
    rsx! {
        SidebarMenu {
            for file in files {
                SidebarMenuItem { key: "{file.path}",
                    SidebarMenuButton {
                        is_active: active() == file.path,
                        onclick: move |_| active.set(file.path),
                        FileIcon {}
                        span { class: "min-w-0 truncate", "{file.name}" }
                        span { class: "text-muted-foreground min-w-0 flex-1 truncate text-xs font-normal", "{folder_of(file.path)}" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Sidebar06() -> Element {
    let active = use_signal(|| "store/src/pages/checkout.rs");
    let mut query = use_signal(String::new);
    let tree = use_tree(tree_config(active));
    let has_query = !query.read().trim().is_empty();
    let open_file = find_node(&ROOT, active()).unwrap_or(&ROOT);
    rsx! {
        DemoFrame {
            SidebarProvider { contained: true, breakpoint: SidebarBreakpoint::Compact, class: "h-full",
                Sidebar { label: "Project files", width: "16rem",
                    SidebarHeader {
                        div { class: "relative",
                            SearchIcon { class: FILTER }
                            Input {
                                class: "pl-7",
                                aria_label: "Filter files",
                                placeholder: "Filter files",
                                value: query(),
                                on_value_change: move |text: String| query.set(text),
                                onkeydown: move |event: KeyboardEvent| {
                                    let is_escape = event.key() == Key::Escape;
                                    if is_escape && has_query {
                                        event.stop_propagation();
                                        query.set(String::new());
                                    }
                                },
                            }
                        }
                    }
                    SidebarContent {
                        SidebarGroup {
                            SidebarGroupLabel { "Harbor store" }
                            if has_query {
                                FoundFiles { query: query(), active }
                            } else {
                                SidebarGroupAction { label: "Close every folder", onclick: move |_| tree.collapse_all(),
                                    ListCollapseIcon {}
                                }
                                Tree { tree, indent: 14.0, aria_label: "Project files",
                                    for item in tree.items() {
                                        FileRow { key: "{item.id()}", item: item.clone(), active }
                                    }
                                }
                            }
                        }
                    }
                }
                SidebarInset {
                    PageBar { title: open_file.name,
                        span { class: "text-muted-foreground text-xs tabular-nums", "{open_file.size}" }
                    }
                    div { class: "flex flex-1 flex-col items-center justify-center gap-2 px-6 pb-12 text-center",
                        FileTextIcon { class: "text-muted-foreground size-6" }
                        p { class: "font-mono text-xs break-all", "{open_file.path}" }
                        p { class: "text-muted-foreground text-[13px]", "The editor would open this file here." }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

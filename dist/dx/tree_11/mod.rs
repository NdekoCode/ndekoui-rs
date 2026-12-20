use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    CodeIcon, FileIcon, FileTextIcon, Icon, IconProps, ImageIcon, ReactBrandIcon, SourceCodeIcon,
};
use ndekoui_dioxus::tree::{
    DragAndDrop, DragTarget, TreeConfig, TreeDataLoader, TreeFeatures, TreeItemInstance, TreeState,
};
use ndekoui_dioxus::use_id;

use self::parts::drag_status::{drag_status_of, move_notice_of, spoken_status_of};
use self::parts::tree_data::{
    Branch, FlatNode, FlatNodes, NodeItem, flatten_branches, is_flat_folder, move_nodes,
    node_name_of,
};
use self::parts::tree_rows::TreeRows;
use crate::components::kbd::{Kbd, KbdGroup};
use crate::components::live_region::LiveRegion;
use crate::components::tree::{Tree, TreeItemLabel, use_tree_with};

static REPOSITORY: Branch = Branch {
    id: "repository",
    name: "Kettlebrook storefront",
    children: &[
        Branch {
            id: "src",
            name: "src",
            children: &[
                Branch {
                    id: "src/checkout",
                    name: "checkout",
                    children: &[
                        Branch {
                            id: "src/checkout/checkout-form.tsx",
                            name: "checkout-form.tsx",
                            children: &[],
                        },
                        Branch {
                            id: "src/checkout/use-cart.ts",
                            name: "use-cart.ts",
                            children: &[],
                        },
                    ],
                },
                Branch {
                    id: "src/storefront.tsx",
                    name: "storefront.tsx",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "emails",
            name: "emails",
            children: &[
                Branch {
                    id: "emails/receipt.tsx",
                    name: "receipt.tsx",
                    children: &[],
                },
                Branch {
                    id: "emails/shipping-notice.tsx",
                    name: "shipping-notice.tsx",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "assets",
            name: "assets",
            children: &[Branch {
                id: "assets/wordmark.svg",
                name: "wordmark.svg",
                children: &[],
            }],
        },
        Branch {
            id: "prices.json",
            name: "prices.json",
            children: &[],
        },
        Branch {
            id: "CHANGELOG.md",
            name: "CHANGELOG.md",
            children: &[],
        },
    ],
};

const OPEN_AT_START: [&str; 2] = ["src", "src/checkout"];

const SELECTED_AT_START: &str = "emails";

const INDENT: f64 = 20.0;

const GLYPH: &str = "text-muted-foreground size-4";

/// A file takes the column of the chevron, so file names and folder names
/// start on one line.
const COMPACT_LABEL: &str = "py-1 leading-5 not-in-data-[folder=true]:ps-2";

const HINT: &str = "text-muted-foreground flex flex-wrap items-center gap-x-1.5 gap-y-1 text-xs";

/// The icon of a file's kind, read from its extension.
fn glyph_of(file_name: &str) -> Icon {
    let mut parts = file_name.rsplit('.');
    let extension = parts.next().unwrap_or_default();
    match extension {
        "tsx" | "jsx" => ReactBrandIcon,
        "ts" | "js" | "mjs" => SourceCodeIcon,
        "json" => CodeIcon,
        "svg" | "png" | "webp" => ImageIcon,
        "md" => FileTextIcon,
        _ => FileIcon,
    }
}

/// Folders first, then names, as `localeCompare` sorts them without
/// telling capitals apart.
fn sort_key_of(node: &FlatNode) -> String {
    let name = node.name.to_lowercase();
    if node.is_folder {
        return format!("0 {name}");
    }
    format!("1 {name}")
}

fn sort_key_in(nodes: &FlatNodes, node_id: &str) -> String {
    let Some(node) = nodes.get(node_id) else {
        return String::new();
    };
    sort_key_of(node)
}

fn sorted_child_ids_of(nodes: &FlatNodes, node_id: &str) -> Vec<String> {
    let Some(node) = nodes.get(node_id) else {
        return Vec::new();
    };
    let mut child_ids = node.child_ids.clone();
    child_ids.sort_by_key(|child_id| sort_key_in(nodes, child_id));
    child_ids
}

fn initial_state() -> TreeState {
    let expanded_ids = OPEN_AT_START.iter().map(|node_id| node_id.to_string());
    TreeState {
        expanded_items: expanded_ids.collect(),
        selected_items: vec![SELECTED_AT_START.to_string()],
        ..TreeState::default()
    }
}

/// The tree reads the files through the signal, so its rows follow every
/// move and stay sorted.
fn tree_config(nodes: Signal<FlatNodes>) -> TreeConfig<NodeItem> {
    let get_item = move |node_id: &str| {
        let nodes = nodes.read();
        nodes.get(node_id).cloned()
    };
    let get_children = move |node_id: &str| {
        let nodes = nodes.read();
        sorted_child_ids_of(&nodes, node_id)
    };
    let data_loader = TreeDataLoader {
        get_item: Rc::new(get_item),
        get_children: Rc::new(get_children),
    };
    TreeConfig {
        initial_state: initial_state(),
        root_item_id: REPOSITORY.id.to_string(),
        get_item_name: Rc::new(node_name_of),
        is_item_folder: Rc::new(is_flat_folder),
        data_loader,
        on_primary_action: None,
    }
}

fn drop_rows(
    mut nodes: Signal<FlatNodes>,
    mut move_notice: Signal<String>,
    rows: Vec<TreeItemInstance>,
    target: DragTarget,
) {
    let moved_ids = rows.iter().map(TreeItemInstance::id);
    let moved_ids: Vec<String> = moved_ids.collect();
    let notice = move_notice_of(&rows, &target);
    move_nodes(&mut nodes.write(), &moved_ids, &target);
    move_notice.set(notice);
}

fn forget_last_move(mut move_notice: Signal<String>) {
    move_notice.set(String::new());
}

fn file_glyph(name: &str) -> Element {
    let glyph = glyph_of(name);
    let props = IconProps {
        class: Some(GLYPH.to_string()),
        ..Default::default()
    };
    glyph(props)
}

fn file_row(item: TreeItemInstance) -> Element {
    let is_file = !item.is_folder();
    let name = item.name();
    rsx! {
        TreeItemLabel { class: COMPACT_LABEL,
            if is_file {
                {file_glyph(&name)}
            }
            span { class: "truncate", "{name}" }
        }
    }
}

/// Files drop on folders, with the pointer or with Control+Shift+D and the
/// arrows; each folder keeps its folders first and its names sorted.
#[component]
pub fn Tree11() -> Element {
    let nodes = use_signal(|| flatten_branches(&REPOSITORY));
    let move_notice = use_signal(String::new);
    let hint_id = use_id();
    let on_drop = move |rows: Vec<TreeItemInstance>, target: DragTarget| {
        drop_rows(nodes, move_notice, rows, target)
    };
    let on_start_keyboard_drag = move || forget_last_move(move_notice);
    let drag_and_drop = DragAndDrop {
        can_reorder: false,
        indent: INDENT,
        on_drop: Rc::new(on_drop),
        on_start_keyboard_drag: Some(Rc::new(on_start_keyboard_drag)),
    };
    let features = TreeFeatures {
        selection: true,
        drag_and_drop: Some(drag_and_drop),
        ..TreeFeatures::default()
    };
    let tree = use_tree_with(tree_config(nodes), features);
    let drag_status = drag_status_of(tree);
    let last_move = move_notice();
    let status = spoken_status_of(drag_status, last_move);

    rsx! {
        div { class: "relative flex w-full flex-col gap-2",
            Tree {
                tree,
                aria_label: REPOSITORY.name,
                indent: INDENT,
                "aria-describedby": hint_id.clone(),
                TreeRows {
                    tree,
                    label: file_row,
                    has_guides: true,
                    travels: true,
                }
            }
            p { id: hint_id, class: HINT,
                "Drop a file on a folder to move it, or press"
                KbdGroup {
                    Kbd { "Ctrl" }
                    Kbd { "Shift" }
                    Kbd { "D" }
                }
            }
            LiveRegion { message: status }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

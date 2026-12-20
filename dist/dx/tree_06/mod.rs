use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FileIcon, PencilIcon};
use ndekoui_dioxus::tree::{
    TreeConfig, TreeDataLoader, TreeFeatures, TreeInstance, TreeItemElement, TreeItemInstance,
    TreeState,
};

use self::parts::tree_data::{
    Branch, FlatNodes, NodeItem, flatten_branches, is_flat_folder, node_name_of,
};
use self::parts::tree_glyphs::entry_glyph;
use self::parts::tree_rows::TreeRows;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::input::Input;
use crate::components::kbd::Kbd;
use crate::components::live_region::LiveRegion;
use crate::components::tree::{Tree, TreeItemLabel, use_tree_with};

static LIBRARY: Branch = Branch {
    id: "library",
    name: "Corvale research library",
    children: &[
        Branch {
            id: "competitors",
            name: "Competitors",
            children: &[
                Branch {
                    id: "pricing-pages",
                    name: "Pricing pages",
                    children: &[],
                },
                Branch {
                    id: "teardown-notes",
                    name: "Teardown notes",
                    children: &[],
                },
                Branch {
                    id: "win-and-loss-calls",
                    name: "Win and loss calls",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "interviews",
            name: "Interviews",
            children: &[
                Branch {
                    id: "churn-round",
                    name: "Churn round",
                    children: &[],
                },
                Branch {
                    id: "onboarding-round",
                    name: "Onboarding round",
                    children: &[],
                },
                Branch {
                    id: "pilot-debriefs",
                    name: "Pilot debriefs",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "market-sizing",
            name: "Market sizing",
            children: &[],
        },
        Branch {
            id: "reading-list",
            name: "Reading list",
            children: &[],
        },
    ],
};

const OPEN_AT_START: [&str; 1] = ["interviews"];

const FOCUSED_AT_START: &str = "churn-round";

/// A line of 20px is what the rename field takes once its margins are
/// counted, so a row keeps its height when it opens.
const LABEL_AS_TALL_AS_THE_FIELD: &str = "leading-5";

const RENAME_FIELD: &str = "-my-1 h-7 flex-1 px-1.5";

fn name_in(nodes: &FlatNodes, node_id: &str) -> String {
    let Some(node) = nodes.get(node_id) else {
        return String::new();
    };
    node.name.to_lowercase()
}

/// The children of `node_id`, sorted by name as `localeCompare` does,
/// without telling capitals apart.
fn sorted_child_ids_of(nodes: &FlatNodes, node_id: &str) -> Vec<String> {
    let Some(node) = nodes.get(node_id) else {
        return Vec::new();
    };
    let mut child_ids = node.child_ids.clone();
    child_ids.sort_by_key(|child_id| name_in(nodes, child_id));
    child_ids
}

fn rename_node(nodes: &mut FlatNodes, node_id: &str, name: String) {
    let Some(node) = nodes.get_mut(node_id) else {
        return;
    };
    node.name = name;
}

/// A field inside a button loses its spaces and its clicks in some
/// browsers, so the row being renamed is a plain element.
fn element_of(row: TreeItemInstance) -> TreeItemElement {
    if row.is_renaming() {
        return TreeItemElement::Div;
    }
    TreeItemElement::Button
}

fn initial_state() -> TreeState {
    let expanded_ids = OPEN_AT_START.iter().map(|node_id| node_id.to_string());
    TreeState {
        expanded_items: expanded_ids.collect(),
        selected_items: vec![FOCUSED_AT_START.to_string()],
        focused_item: Some(FOCUSED_AT_START.to_string()),
        ..TreeState::default()
    }
}

fn rename_focused_row(tree: TreeInstance) {
    let Some(focused_row) = tree.focused_item() else {
        return;
    };
    focused_row.start_renaming();
}

/// Selects the whole name once the field has the focus.
const SELECT_FIELD: &str = "document.activeElement?.select?.();";

/// The tree reads the nodes through the signal, so its rows follow every
/// rename and stay sorted.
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
        root_item_id: LIBRARY.id.to_string(),
        get_item_name: Rc::new(node_name_of),
        is_item_folder: Rc::new(is_flat_folder),
        data_loader,
        on_primary_action: None,
    }
}

fn rename_row(
    mut nodes: Signal<FlatNodes>,
    mut notice: Signal<String>,
    row: TreeItemInstance,
    typed_name: String,
) {
    let trimmed_name = typed_name.trim();
    let new_name = trimmed_name.to_string();
    let old_name = row.name();
    let is_blank = new_name.is_empty();
    let is_unchanged = new_name == old_name;
    if is_blank || is_unchanged {
        return;
    }
    let row_id = row.id();
    let message = format!("Renamed {old_name} to {new_name}");
    rename_node(&mut nodes.write(), &row_id, new_name);
    notice.set(message);
}

fn focus_field(field: Rc<MountedData>) {
    spawn(async move {
        let _ = field.set_focus(true).await;
    });
}

/// The field that renames `row`: it takes the focus with the whole name
/// selected, Enter keeps the new name, and Escape or leaving it drops it.
#[component]
fn RenameField(row: TreeItemInstance) -> Element {
    let tree = row.tree();
    let name = row.name();
    let value = tree.renaming_value();

    rsx! {
        Input {
            value,
            on_value_change: move |value: String| tree.set_renaming_value(value),
            onblur: move |_| tree.abort_renaming(),
            onclick: move |event: MouseEvent| event.stop_propagation(),
            onfocus: move |_| {
                let _ = document::eval(SELECT_FIELD);
            },
            onmounted: move |event: MountedEvent| focus_field(event.data()),
            aria_label: "New name for {name}",
            class: RENAME_FIELD,
        }
    }
}

/// The row's name, or the field that renames it.
#[component]
fn RowName(row: TreeItemInstance) -> Element {
    if row.is_renaming() {
        return rsx! {
            RenameField { row }
        };
    }
    let name = row.name();
    rsx! {
        span { class: "truncate", "{name}" }
    }
}

fn file_row(item: TreeItemInstance) -> Element {
    let is_folder = item.is_folder();
    rsx! {
        TreeItemLabel { class: LABEL_AS_TALL_AS_THE_FIELD,
            {entry_glyph(is_folder, FileIcon)}
            RowName { row: item }
        }
    }
}

/// F2 or the Rename button opens a field on the focused row; the new name
/// sorts the row to its place.
#[component]
pub fn Tree06() -> Element {
    let nodes = use_signal(|| flatten_branches(&LIBRARY));
    let notice = use_signal(String::new);
    let on_rename =
        move |row: TreeItemInstance, typed_name: String| rename_row(nodes, notice, row, typed_name);
    let features = TreeFeatures {
        selection: true,
        renaming: true,
        on_rename: Some(Rc::new(on_rename)),
        ..TreeFeatures::default()
    };
    let tree = use_tree_with(tree_config(nodes), features);

    rsx! {
        div { class: "relative flex w-full flex-col gap-2",
            div { class: "flex items-center justify-between gap-2",
                h3 { class: "text-muted-foreground truncate text-xs font-medium", "Research library" }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    "aria-keyshortcuts": "F2",
                    onclick: move |_| rename_focused_row(tree),
                    PencilIcon {}
                    "Rename"
                    Kbd { "F2" }
                }
            }
            Tree { tree, aria_label: LIBRARY.name,
                TreeRows {
                    tree,
                    label: file_row,
                    element: element_of,
                    travels: true,
                }
            }
            LiveRegion { message: notice() }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

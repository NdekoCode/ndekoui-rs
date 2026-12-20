use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::tree::{
    DragAndDrop, DragTarget, TreeConfig, TreeDataLoader, TreeFeatures, TreeItemInstance, TreeState,
};
use ndekoui_dioxus::use_id;

use self::parts::drag_status::{drag_status_of, move_notice_of, spoken_status_of};
use self::parts::tree_data::{
    Branch, FlatNodes, NodeItem, flatten_branches, is_flat_folder, move_nodes, node_name_of,
};
use self::parts::tree_glyphs::folder_glyph;
use self::parts::tree_rows::TreeRows;
use crate::components::kbd::{Kbd, KbdGroup};
use crate::components::live_region::LiveRegion;
use crate::components::tree::{Tree, TreeDragLine, TreeItemLabel, use_tree_with};

static SITE_MENU: Branch = Branch {
    id: "site-menu",
    name: "Mossline site menu",
    children: &[
        Branch {
            id: "product",
            name: "Product",
            children: &[
                Branch {
                    id: "planner",
                    name: "Planner",
                    children: &[],
                },
                Branch {
                    id: "timesheets",
                    name: "Timesheets",
                    children: &[],
                },
                Branch {
                    id: "invoicing",
                    name: "Invoicing",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "solutions",
            name: "Solutions",
            children: &[
                Branch {
                    id: "for-agencies",
                    name: "For agencies",
                    children: &[],
                },
                Branch {
                    id: "for-freelancers",
                    name: "For freelancers",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "resources",
            name: "Resources",
            children: &[
                Branch {
                    id: "guides",
                    name: "Guides",
                    children: &[],
                },
                Branch {
                    id: "changelog",
                    name: "Changelog",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "pricing",
            name: "Pricing",
            children: &[],
        },
        Branch {
            id: "contact",
            name: "Contact",
            children: &[],
        },
    ],
};

const OPEN_AT_START: [&str; 2] = ["product", "resources"];

const SELECTED_AT_START: &str = "timesheets";

const INDENT: f64 = 20.0;

const HINT: &str = "text-muted-foreground flex flex-wrap items-center gap-x-1.5 gap-y-1 text-xs";

fn child_ids_in(nodes: &FlatNodes, node_id: &str) -> Vec<String> {
    let Some(node) = nodes.get(node_id) else {
        return Vec::new();
    };
    node.child_ids.clone()
}

fn initial_state() -> TreeState {
    let expanded_ids = OPEN_AT_START.iter().map(|node_id| node_id.to_string());
    TreeState {
        expanded_items: expanded_ids.collect(),
        selected_items: vec![SELECTED_AT_START.to_string()],
        ..TreeState::default()
    }
}

/// The tree reads the menu through the signal, so its rows follow every
/// move.
fn tree_config(nodes: Signal<FlatNodes>) -> TreeConfig<NodeItem> {
    let get_item = move |node_id: &str| {
        let nodes = nodes.read();
        nodes.get(node_id).cloned()
    };
    let get_children = move |node_id: &str| {
        let nodes = nodes.read();
        child_ids_in(&nodes, node_id)
    };
    let data_loader = TreeDataLoader {
        get_item: Rc::new(get_item),
        get_children: Rc::new(get_children),
    };
    TreeConfig {
        initial_state: initial_state(),
        root_item_id: SITE_MENU.id.to_string(),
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

fn menu_row(item: TreeItemInstance) -> Element {
    let is_folder = item.is_folder();
    let name = item.name();
    rsx! {
        TreeItemLabel {
            if is_folder {
                {folder_glyph()}
            }
            span { class: "truncate", "{name}" }
        }
    }
}

/// Rows drag to a new place with the pointer, or with Control+Shift+D and
/// the arrows; screen readers hear where a drag from the keyboard is.
#[component]
pub fn Tree05() -> Element {
    let nodes = use_signal(|| flatten_branches(&SITE_MENU));
    let move_notice = use_signal(String::new);
    let hint_id = use_id();
    let on_drop = move |rows: Vec<TreeItemInstance>, target: DragTarget| {
        drop_rows(nodes, move_notice, rows, target)
    };
    let on_start_keyboard_drag = move || forget_last_move(move_notice);
    let drag_and_drop = DragAndDrop {
        can_reorder: true,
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
                aria_label: SITE_MENU.name,
                indent: INDENT,
                "aria-describedby": hint_id.clone(),
                TreeRows { tree, label: menu_row, travels: true }
                TreeDragLine {}
            }
            p { id: hint_id, class: HINT,
                "Drag rows to reorder them, or press"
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

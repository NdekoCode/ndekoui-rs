use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::FolderIcon;
use ndekoui_dioxus::tree::{CustomHotkey, Modifiers, TreeFeatures, TreeInstance, TreeItemInstance};

use self::parts::tree_data::{Branch, branch_config, find_branch, parent_of};
use self::parts::tree_glyphs::folder_glyph;
use self::parts::tree_rows::TreeRows;
use crate::components::motion_word_roll::WordRoll;
use crate::components::live_region::LiveRegion;
use crate::components::tree::{Tree, TreeItemLabel, use_tree_with};

static WORKSPACE: Branch = Branch {
    id: "workspace",
    name: "Wrenfield workspace",
    children: &[
        Branch {
            id: "projects",
            name: "Projects",
            children: &[
                Branch {
                    id: "storefront",
                    name: "Storefront",
                    children: &[
                        Branch {
                            id: "storefront-source",
                            name: "Source",
                            children: &[],
                        },
                        Branch {
                            id: "storefront-tests",
                            name: "Tests",
                            children: &[],
                        },
                        Branch {
                            id: "storefront-docs",
                            name: "Docs",
                            children: &[],
                        },
                    ],
                },
                Branch {
                    id: "billing-service",
                    name: "Billing service",
                    children: &[
                        Branch {
                            id: "billing-source",
                            name: "Source",
                            children: &[],
                        },
                        Branch {
                            id: "billing-migrations",
                            name: "Migrations",
                            children: &[],
                        },
                    ],
                },
                Branch {
                    id: "mobile-app",
                    name: "Mobile app",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "shared",
            name: "Shared",
            children: &[
                Branch {
                    id: "brand",
                    name: "Brand",
                    children: &[],
                },
                Branch {
                    id: "legal",
                    name: "Legal",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "archive",
            name: "Archive",
            children: &[],
        },
    ],
};

const OPEN_AT_START: [&str; 2] = ["projects", "storefront"];

const SELECTED_AT_START: &str = "storefront-tests";

/// Opens the folder `Enter` lands on.
const OPEN_FOLDER_KEY: &str = "Enter";

const PLAIN_FOLDER: &str = "text-muted-foreground size-4";

fn toggle_folder(row: &TreeItemInstance) {
    if !row.is_folder() {
        return;
    }
    if row.is_expanded() {
        row.collapse();
        return;
    }
    row.expand();
}

fn apply_click_to_selection(row: &TreeItemInstance, modifiers: Modifiers) {
    let keeps_others = modifiers.control || modifiers.meta;
    if modifiers.shift {
        row.select_up_to(keeps_others);
        return;
    }
    if keeps_others {
        row.toggle_select();
        return;
    }
    let tree = row.tree();
    tree.set_selected_items(vec![row.id()]);
}

fn open_focused_folder(tree: TreeInstance) {
    let Some(focused_row) = tree.focused_item() else {
        return;
    };
    toggle_folder(&focused_row);
}

/// A click only selects here, as in a file manager: opening a folder takes
/// a double click, Enter or the arrow keys.
fn select_row(row: TreeItemInstance, modifiers: Modifiers) {
    apply_click_to_selection(&row, modifiers);
    row.set_focused();
}

fn open_row(row: TreeItemInstance) {
    row.primary_action();
    toggle_folder(&row);
}

fn path_names_of(folder_id: &str) -> Vec<&'static str> {
    if folder_id == WORKSPACE.id {
        return Vec::new();
    }
    let Some(parent) = parent_of(&WORKSPACE, folder_id) else {
        return Vec::new();
    };
    let mut names = path_names_of(parent.id);
    if let Some(folder) = find_branch(&WORKSPACE, folder_id) {
        names.push(folder.name);
    }
    names
}

fn selection_label_of(selected_ids: &[String]) -> String {
    let count = selected_ids.len();
    if count == 0 {
        return "No folder selected".to_string();
    }
    if count > 1 {
        return format!("{count} folders selected");
    }
    let names = path_names_of(&selected_ids[0]);
    names.join(" / ")
}

fn tree_features() -> TreeFeatures {
    let open_folder = CustomHotkey {
        hotkey: OPEN_FOLDER_KEY,
        handler: Rc::new(open_focused_folder),
    };
    TreeFeatures {
        selection: true,
        hotkeys: vec![open_folder],
        on_click: Some(Rc::new(select_row)),
        on_double_click: Some(Rc::new(open_row)),
        ..TreeFeatures::default()
    }
}

fn folder_mark(can_open: bool) -> Element {
    if can_open {
        return folder_glyph();
    }
    rsx! {
        FolderIcon { class: PLAIN_FOLDER }
    }
}

fn folder_row(item: TreeItemInstance) -> Element {
    let can_open = item.is_folder();
    let name = item.name();
    rsx! {
        TreeItemLabel {
            {folder_mark(can_open)}
            span { class: "truncate", "{name}" }
        }
    }
}

/// A click selects a folder and a double click or Enter opens it, while
/// the highlight glides to the selected row.
#[component]
pub fn Tree09() -> Element {
    let mut config = branch_config(&WORKSPACE, &OPEN_AT_START);
    config.initial_state.selected_items = vec![SELECTED_AT_START.to_string()];
    let tree = use_tree_with(config, tree_features());
    let state = tree.state();
    let selection_label = selection_label_of(&state.selected_items);
    let spoken = format!("Working folder: {selection_label}");

    rsx! {
        div { class: "relative flex w-full flex-col gap-2",
            Tree { tree, aria_label: WORKSPACE.name,
                TreeRows { tree, label: folder_row }
            }
            p { class: "text-muted-foreground flex flex-wrap items-baseline gap-x-1.5 text-xs",
                "Working folder"
                WordRoll {
                    text: selection_label,
                    class: "text-foreground font-medium",
                }
            }
            LiveRegion { message: spoken }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

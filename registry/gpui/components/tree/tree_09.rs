use std::rc::Rc;

use ndekoui_gpui::icons::FolderIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tree::{CustomHotkey, Modifiers, TreeFeatures, TreeInstance, TreeItemInstance};

use crate::components::core::word_roll::WordRoll;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::tree::{Tree, TreeItemLabel, use_tree_with};

use super::parts::tree_data::{Branch, branch_config, find_branch, parent_of};
use super::parts::tree_glyphs::folder_glyph;
use super::parts::tree_rows::TreeRows;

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

const OPEN_FOLDER_KEY: &str = "Enter";

fn plain_folder_look() -> Look {
    Look::new().text_color(theme().muted_foreground).size_4()
}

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

fn folder_mark(can_open: bool) -> AnyElement {
    if can_open {
        return folder_glyph();
    }
    FolderIcon::new()
        .look(plain_folder_look())
        .into_any_element()
}

fn folder_row(item: TreeItemInstance) -> AnyElement {
    let can_open = item.is_folder();
    let name = item.name();
    TreeItemLabel::new()
        .child(folder_mark(can_open))
        .child(div().look(Look::new().truncate()).child(name))
        .into_any_element()
}

pub struct Tree09 {
    key: Key,
}

component!(Tree09);
ndekoui_gpui::default_new!(Tree09);

#[allow(dead_code)]
impl Tree09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tree09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut config = branch_config(&WORKSPACE, &OPEN_AT_START);
        config.initial_state.selected_items = vec![SELECTED_AT_START.to_string()];
        let tree = use_tree_with(window, cx, config, tree_features());
        let state = tree.state();
        let selection_label = selection_label_of(&state.selected_items);
        let spoken = format!("Working folder: {selection_label}");

        div()
            .look(Look::new().relative().flex().w_full().flex_col().gap_2())
            .child(
                Tree::new()
                    .tree(tree)
                    .aria_label(WORKSPACE.name)
                    .child(TreeRows::new(tree, folder_row)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .flex_wrap()
                            .items_baseline()
                            .gap_x_1p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Working folder")
                    .child(
                        WordRoll::new()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .text(selection_label),
                    ),
            )
            .child(LiveRegion::new().message(spoken))
    }
}

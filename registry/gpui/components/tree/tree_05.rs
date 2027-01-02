use std::rc::Rc;

use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tree::{
    DragAndDrop, DragTarget, TreeConfig, TreeDataLoader, TreeFeatures, TreeItemInstance, TreeState,
};

use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::tree::{Tree, TreeDragLine, TreeItemLabel, use_tree_with};

use super::parts::drag_status::{drag_status_of, move_notice_of, spoken_status_of};
use super::parts::tree_data::{
    Branch, FlatNodes, NodeItem, flatten_branches, is_flat_folder, move_nodes, node_name_of,
};
use super::parts::tree_glyphs::folder_glyph;
use super::parts::tree_rows::TreeRows;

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

fn hint_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_1p5()
        .gap_y_1()
        .text_xs()
        .line_height(rems(1.0))
}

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

fn tree_config(nodes: Signal<FlatNodes>) -> TreeConfig<NodeItem> {
    let get_item = {
        let nodes = nodes.clone();
        move |node_id: &str| {
            let nodes = nodes.read();
            nodes.get(node_id).cloned()
        }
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
    nodes: Signal<FlatNodes>,
    move_notice: Signal<String>,
    rows: Vec<TreeItemInstance>,
    target: DragTarget,
) {
    let moved_ids = rows.iter().map(TreeItemInstance::id);
    let moved_ids: Vec<String> = moved_ids.collect();
    let notice = move_notice_of(&rows, &target);
    move_nodes(&mut nodes.write(), &moved_ids, &target);
    move_notice.set(notice);
}

fn forget_last_move(move_notice: Signal<String>) {
    move_notice.set(String::new());
}

fn menu_row(item: TreeItemInstance) -> AnyElement {
    let is_folder = item.is_folder();
    let name = item.name();
    TreeItemLabel::new()
        .when(is_folder, |parent| parent.child(folder_glyph()))
        .child(div().look(Look::new().truncate()).child(name))
        .into_any_element()
}

pub struct Tree05 {
    key: Key,
}

component!(Tree05);
ndekoui_gpui::default_new!(Tree05);

#[allow(dead_code)]
impl Tree05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tree05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let nodes = use_signal(window, cx, || flatten_branches(&SITE_MENU));
        let move_notice = use_signal(window, cx, String::new);
        let on_drop = {
            let move_notice = move_notice.clone();
            let nodes = nodes.clone();
            move |rows: Vec<TreeItemInstance>, target: DragTarget| {
                drop_rows(nodes, move_notice, rows, target)
            }
        };
        let on_start_keyboard_drag = {
            let move_notice = move_notice.clone();
            move || forget_last_move(move_notice)
        };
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
        let tree = use_tree_with(window, cx, tree_config(nodes), features);
        let drag_status = drag_status_of(tree);
        let last_move = move_notice();
        let status = spoken_status_of(drag_status, last_move);

        div()
            .look(Look::new().relative().flex().w_full().flex_col().gap_2())
            .child(
                Tree::new()
                    .tree(tree)
                    .aria_label(SITE_MENU.name)
                    .indent(INDENT)
                    .child(TreeRows::new(tree, menu_row).travels(true))
                    .child(TreeDragLine::new()),
            )
            .child(
                div()
                    .look(hint_look())
                    .child("Drag rows to reorder them, or press")
                    .child(
                        KbdGroup::new()
                            .child(Kbd::new().child("Ctrl"))
                            .child(Kbd::new().child("Shift"))
                            .child(Kbd::new().child("D")),
                    ),
            )
            .child(LiveRegion::new().message(status))
    }
}

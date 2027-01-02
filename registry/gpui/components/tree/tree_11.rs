use std::rc::Rc;

use ndekoui_gpui::icons::{
    CodeIcon, FileIcon, FileTextIcon, Icon, ImageIcon, ReactBrandIcon, SourceCodeIcon,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tree::{
    DragAndDrop, DragTarget, TreeConfig, TreeDataLoader, TreeFeatures, TreeItemInstance, TreeState,
};

use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::tree::{Tree, TreeItemLabel, use_tree_with};

use super::parts::drag_status::{drag_status_of, move_notice_of, spoken_status_of};
use super::parts::tree_data::{
    Branch, FlatNode, FlatNodes, NodeItem, flatten_branches, is_flat_folder, move_nodes,
    node_name_of,
};
use super::parts::tree_rows::TreeRows;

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

fn glyph_look() -> Look {
    Look::new().text_color(theme().muted_foreground).size_4()
}

fn compact_label_look() -> Look {
    Look::new()
        .py_1()
        .line_height(rems(1.25))
        .unless_in_data("folder=true", |look| look.pl_2())
}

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

fn file_glyph(name: &str) -> AnyElement {
    let glyph = glyph_of(name);
    glyph.draw().look(glyph_look()).into_any_element()
}

fn file_row(item: TreeItemInstance) -> AnyElement {
    let is_file = !item.is_folder();
    let name = item.name();
    TreeItemLabel::new()
        .look(compact_label_look())
        .when(is_file, |parent| parent.child(file_glyph(&name)))
        .child(div().look(Look::new().truncate()).child(name))
        .into_any_element()
}

pub struct Tree11 {
    key: Key,
}

component!(Tree11);
ndekoui_gpui::default_new!(Tree11);

#[allow(dead_code)]
impl Tree11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tree11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let nodes = use_signal(window, cx, || flatten_branches(&REPOSITORY));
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
        let tree = use_tree_with(window, cx, tree_config(nodes), features);
        let drag_status = drag_status_of(tree);
        let last_move = move_notice();
        let status = spoken_status_of(drag_status, last_move);

        div()
            .look(Look::new().relative().flex().w_full().flex_col().gap_2())
            .child(
                Tree::new()
                    .tree(tree)
                    .aria_label(REPOSITORY.name)
                    .indent(INDENT)
                    .child(TreeRows::new(tree, file_row).has_guides(true).travels(true)),
            )
            .child(
                div()
                    .look(hint_look())
                    .child("Drop a file on a folder to move it, or press")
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

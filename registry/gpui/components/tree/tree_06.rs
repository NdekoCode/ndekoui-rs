use std::rc::Rc;

use gpui::{ClickEvent, FocusHandle};
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::icons::{FileIcon, PencilIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tree::{
    TreeConfig, TreeDataLoader, TreeFeatures, TreeInstance, TreeItemElement, TreeItemInstance,
    TreeState,
};
use ndekoui_gpui::{control, page};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::tree::{Tree, TreeItemLabel, use_tree_with};

use super::parts::tree_data::{
    Branch, FlatNodes, NodeItem, flatten_branches, is_flat_folder, node_name_of,
};
use super::parts::tree_glyphs::entry_glyph;
use super::parts::tree_rows::TreeRows;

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

fn label_as_tall_as_the_field_look() -> Look {
    Look::new().line_height(rems(1.25))
}

fn rename_field_look() -> Look {
    Look::new().my_neg_1().h_7().flex_1().px_1p5()
}

fn name_in(nodes: &FlatNodes, node_id: &str) -> String {
    let Some(node) = nodes.get(node_id) else {
        return String::new();
    };
    node.name.to_lowercase()
}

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
        root_item_id: LIBRARY.id.to_string(),
        get_item_name: Rc::new(node_name_of),
        is_item_folder: Rc::new(is_flat_folder),
        data_loader,
        on_primary_action: None,
    }
}

fn rename_row(
    nodes: Signal<FlatNodes>,
    notice: Signal<String>,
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

fn focus_field(field: FocusHandle) {
    spawn(async move {
        control::focus(&field);
    });
}

struct RenameField {
    key: Key,
    row: TreeItemInstance,
}

component!(RenameField);

impl RenameField {
    #[track_caller]
    pub fn new(row: TreeItemInstance) -> Self {
        Self {
            key: Key::here(),
            row,
        }
    }
}

impl RenderOnce for RenameField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { row, .. } = self;

        let tree = row.tree();
        let name = row.name();
        let value = tree.renaming_value();

        Input::new()
            .look(rename_field_look())
            .value(value)
            .on_value_change({
                let tree = tree.clone();
                move |value: String| tree.set_renaming_value(value)
            })
            .on_blur(move |_| tree.abort_renaming())
            .on_click(move |_: ClickEvent| stop_propagation())
            .on_focus(move |_| {
                page::select_active();
            })
            .on_mounted(move |event: FocusHandle| focus_field(event))
            .aria_label(format!("New name for {name}"))
    }
}

struct RowName {
    key: Key,
    row: TreeItemInstance,
}

component!(RowName);

impl RowName {
    #[track_caller]
    pub fn new(row: TreeItemInstance) -> Self {
        Self {
            key: Key::here(),
            row,
        }
    }
}

impl RenderOnce for RowName {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { row, .. } = self;

        if row.is_renaming() {
            return RenameField::new(row).into_any_element();
        }
        let name = row.name();
        div()
            .look(Look::new().truncate())
            .child(name)
            .into_any_element()
    }
}

fn file_row(item: TreeItemInstance) -> AnyElement {
    let is_folder = item.is_folder();
    TreeItemLabel::new()
        .look(label_as_tall_as_the_field_look())
        .child(entry_glyph(is_folder, FileIcon))
        .child(RowName::new(item))
        .into_any_element()
}

pub struct Tree06 {
    key: Key,
}

component!(Tree06);
ndekoui_gpui::default_new!(Tree06);

#[allow(dead_code)]
impl Tree06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tree06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let nodes = use_signal(window, cx, || flatten_branches(&LIBRARY));
        let notice = use_signal(window, cx, String::new);
        let on_rename = {
            let nodes = nodes.clone();
            let notice = notice.clone();
            move |row: TreeItemInstance, typed_name: String| {
                rename_row(nodes, notice, row, typed_name)
            }
        };
        let features = TreeFeatures {
            selection: true,
            renaming: true,
            on_rename: Some(Rc::new(on_rename)),
            ..TreeFeatures::default()
        };
        let tree = use_tree_with(window, cx, tree_config(nodes), features);

        div()
            .look(Look::new().relative().flex().w_full().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Research library"),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .aria_keyshortcuts("F2")
                            .on_click({
                                let tree = tree.clone();
                                move |_| rename_focused_row(tree)
                            })
                            .child(PencilIcon::new())
                            .child("Rename")
                            .child(Kbd::new().child("F2")),
                    ),
            )
            .child(
                Tree::new().tree(tree).aria_label(LIBRARY.name).child(
                    TreeRows::new(tree, file_row)
                        .element(element_of)
                        .travels(true),
                ),
            )
            .child(LiveRegion::new().message(notice()))
    }
}

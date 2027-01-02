use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tree::{TreeConfig, TreeFeatures, TreeItemInstance};

use crate::components::core::word_roll::WordRoll;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::tree::{Tree, TreeItemLabel, use_tree_with};

use super::parts::item_checkbox::ItemCheckbox;
use super::parts::tree_data::{Branch, BranchItem, branch_config, count_in, leaf_ids_of};
use super::parts::tree_rows::TreeRows;

static NETWORK: Branch = Branch {
    id: "network",
    name: "Calder Freight depots",
    children: &[
        Branch {
            id: "north",
            name: "North",
            children: &[
                Branch {
                    id: "leeds",
                    name: "Leeds",
                    children: &[],
                },
                Branch {
                    id: "newcastle",
                    name: "Newcastle",
                    children: &[],
                },
                Branch {
                    id: "carlisle",
                    name: "Carlisle",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "midlands",
            name: "Midlands",
            children: &[
                Branch {
                    id: "derby",
                    name: "Derby",
                    children: &[],
                },
                Branch {
                    id: "coventry",
                    name: "Coventry",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "south",
            name: "South",
            children: &[
                Branch {
                    id: "reading",
                    name: "Reading",
                    children: &[],
                },
                Branch {
                    id: "south-coast",
                    name: "South coast",
                    children: &[
                        Branch {
                            id: "southampton",
                            name: "Southampton",
                            children: &[],
                        },
                        Branch {
                            id: "exeter",
                            name: "Exeter",
                            children: &[],
                        },
                    ],
                },
            ],
        },
    ],
};

const OPEN_AT_START: [&str; 2] = ["north", "south"];

const PICKED_AT_START: [&str; 3] = ["leeds", "newcastle", "reading"];

fn report_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
}

fn report_label_of(depot_count: usize) -> String {
    if depot_count == 0 {
        return "No depot in the report".to_string();
    }
    if depot_count == 1 {
        return "1 depot in the report".to_string();
    }
    format!("{depot_count} depots in the report")
}

fn depot_count_of(checked_items: &[String]) -> usize {
    let depot_ids = leaf_ids_of(&NETWORK);
    count_in(&depot_ids, checked_items)
}

fn tree_config() -> TreeConfig<BranchItem> {
    let mut config = branch_config(&NETWORK, &OPEN_AT_START);
    let picked_ids = PICKED_AT_START.iter().map(|depot_id| depot_id.to_string());
    config.initial_state.checked_items = picked_ids.collect();
    config
}

fn tree_features() -> TreeFeatures {
    TreeFeatures {
        selection: true,
        ..TreeFeatures::default()
    }
}

fn item_checkbox(item: TreeItemInstance) -> AnyElement {
    ItemCheckbox::new(item).into_any_element()
}

fn name_row(_item: TreeItemInstance) -> AnyElement {
    TreeItemLabel::new().into_any_element()
}

pub struct Tree14 {
    key: Key,
}

component!(Tree14);
ndekoui_gpui::default_new!(Tree14);

#[allow(dead_code)]
impl Tree14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tree14 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tree = use_tree_with(window, cx, tree_config(), tree_features());
        let state = tree.state();
        let depot_count = depot_count_of(&state.checked_items);
        let report_label = report_label_of(depot_count);
        let rolled_count = depot_count as f64;

        div()
            .look(Look::new().relative().flex().w_full().flex_col().gap_2())
            .child(
                Tree::new()
                    .tree(tree)
                    .aria_label(NETWORK.name)
                    .child(TreeRows::new(tree, name_row).leading(item_checkbox)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_x_3()
                            .gap_y_1(),
                    )
                    .child(
                        WordRoll::new()
                            .look(report_look())
                            .text(report_label.clone())
                            .value(rolled_count),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center())
                            .child(
                                Button::new()
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click({
                                        let tree = tree.clone();
                                        move |_| {
                                            let depot_ids = leaf_ids_of(&NETWORK);
                                            tree.set_checked_items(depot_ids);
                                        }
                                    })
                                    .child("Select all"),
                            )
                            .child(
                                Button::new()
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| tree.set_checked_items(Vec::new()))
                                    .child("Clear"),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(report_label))
    }
}

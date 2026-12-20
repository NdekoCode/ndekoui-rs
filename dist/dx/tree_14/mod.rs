use dioxus::prelude::*;
use ndekoui_dioxus::tree::{TreeConfig, TreeFeatures, TreeItemInstance};

use self::parts::item_checkbox::ItemCheckbox;
use self::parts::tree_data::{Branch, BranchItem, branch_config, count_in, leaf_ids_of};
use self::parts::tree_rows::TreeRows;
use crate::components::motion_word_roll::WordRoll;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::live_region::LiveRegion;
use crate::components::tree::{Tree, TreeItemLabel, use_tree_with};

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

const REPORT: &str = "text-muted-foreground text-xs tabular-nums";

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

fn item_checkbox(item: TreeItemInstance) -> Element {
    rsx! {
        ItemCheckbox { item }
    }
}

fn name_row(_item: TreeItemInstance) -> Element {
    rsx! {
        TreeItemLabel {}
    }
}

/// A checkbox before each row, folders following their items, with Select
/// all and Clear under the tree.
#[component]
pub fn Tree14() -> Element {
    let tree = use_tree_with(tree_config(), tree_features());
    let state = tree.state();
    let depot_count = depot_count_of(&state.checked_items);
    let report_label = report_label_of(depot_count);
    let rolled_count = depot_count as f64;

    rsx! {
        div { class: "relative flex w-full flex-col gap-2",
            Tree { tree, aria_label: NETWORK.name,
                TreeRows { tree, label: name_row, leading: item_checkbox }
            }
            div { class: "flex flex-wrap items-center justify-between gap-x-3 gap-y-1",
                WordRoll {
                    text: report_label.clone(),
                    value: rolled_count,
                    class: REPORT,
                }
                div { class: "flex items-center",
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| {
                            let depot_ids = leaf_ids_of(&NETWORK);
                            tree.set_checked_items(depot_ids);
                        },
                        "Select all"
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| tree.set_checked_items(Vec::new()),
                        "Clear"
                    }
                }
            }
            LiveRegion { message: report_label }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

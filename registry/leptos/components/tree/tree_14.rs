use leptos::prelude::*;
use ndekoui_leptos::tree::{TreeConfig, TreeFeatures, TreeItemInstance};

use super::parts::item_checkbox::ItemCheckbox;
use super::parts::tree_data::{Branch, BranchItem, branch_config, count_in, leaf_ids_of};
use super::parts::tree_rows::TreeRows;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::tree::{Tree, TreeItemLabel, use_tree_with};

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

fn item_checkbox(item: TreeItemInstance) -> AnyView {
    view! { <ItemCheckbox item=item /> }.into_any()
}

fn name_row(_item: TreeItemInstance) -> AnyView {
    view! { <TreeItemLabel /> }.into_any()
}

/// A checkbox before each row, folders following their items, with Select
/// all and Clear under the tree.
#[component]
pub fn Tree14() -> impl IntoView {
    let tree = use_tree_with(tree_config(), tree_features());
    let depot_count = Signal::derive(move || {
        let state = tree.state();
        depot_count_of(&state.checked_items)
    });
    let report_label = Signal::derive(move || report_label_of(depot_count.get()));
    let rolled_count = Signal::derive(move || depot_count.get() as f64);
    let pick_every_depot = move |_| {
        let depot_ids = leaf_ids_of(&NETWORK);
        tree.set_checked_items(depot_ids);
    };
    let clear_depots = move |_| tree.set_checked_items(Vec::new());

    view! {
        <div class="relative flex w-full flex-col gap-2">
            <Tree tree=tree aria_label=NETWORK.name>
                <TreeRows tree=tree label=name_row leading=item_checkbox />
            </Tree>
            <div class="flex flex-wrap items-center justify-between gap-x-3 gap-y-1">
                <WordRoll text=report_label value=rolled_count class=REPORT />
                <div class="flex items-center">
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=pick_every_depot
                    >
                        "Select all"
                    </Button>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=clear_depots
                    >
                        "Clear"
                    </Button>
                </div>
            </div>
            <LiveRegion message=report_label />
        </div>
    }
}

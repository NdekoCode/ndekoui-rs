use dioxus::prelude::*;
use ndekoui_dioxus::tree::{TreeConfig, TreeFeatures, TreeItemInstance};

use self::parts::item_checkbox::ItemCheckbox;
use self::parts::tree_data::{Branch, BranchItem, branch_config, count_in, leaf_ids_of};
use self::parts::tree_rows::TreeRows;
use crate::components::motion_word_roll::WordRoll;
use crate::components::live_region::LiveRegion;
use crate::components::tree::{Tree, TreeItemLabel, use_tree_with};

static NOTIFICATIONS: Branch = Branch {
    id: "notifications",
    name: "Harbor push notifications",
    children: &[
        Branch {
            id: "projects",
            name: "Projects",
            children: &[
                Branch {
                    id: "tasks",
                    name: "Tasks",
                    children: &[
                        Branch {
                            id: "assigned-to-me",
                            name: "Assigned to me",
                            children: &[],
                        },
                        Branch {
                            id: "due-tomorrow",
                            name: "Due tomorrow",
                            children: &[],
                        },
                        Branch {
                            id: "marked-done",
                            name: "Marked done",
                            children: &[],
                        },
                    ],
                },
                Branch {
                    id: "mentions",
                    name: "Comments and mentions",
                    children: &[],
                },
                Branch {
                    id: "weekly-summary",
                    name: "Weekly summary",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "billing",
            name: "Billing",
            children: &[
                Branch {
                    id: "invoice-ready",
                    name: "Invoice ready",
                    children: &[],
                },
                Branch {
                    id: "payment-failed",
                    name: "Payment failed",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "security",
            name: "Security",
            children: &[
                Branch {
                    id: "new-sign-in",
                    name: "New sign-in",
                    children: &[],
                },
                Branch {
                    id: "password-changed",
                    name: "Password changed",
                    children: &[],
                },
            ],
        },
    ],
};

const OPEN_AT_START: [&str; 2] = ["projects", "tasks"];

const ON_AT_START: [&str; 4] = [
    "assigned-to-me",
    "due-tomorrow",
    "payment-failed",
    "new-sign-in",
];

const SUMMARY: &str = "text-muted-foreground text-xs tabular-nums";

fn on_count_of(checked_items: &[String]) -> usize {
    let alert_ids = leaf_ids_of(&NOTIFICATIONS);
    count_in(&alert_ids, checked_items)
}

fn summary_of(on_count: usize) -> String {
    let alert_ids = leaf_ids_of(&NOTIFICATIONS);
    let alert_count = alert_ids.len();
    format!("{on_count} of {alert_count} on")
}

fn tree_config() -> TreeConfig<BranchItem> {
    let mut config = branch_config(&NOTIFICATIONS, &OPEN_AT_START);
    let on_ids = ON_AT_START.iter().map(|alert_id| alert_id.to_string());
    config.initial_state.checked_items = on_ids.collect();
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

/// A checkbox at the end of each row, folders following their items, and a
/// count that rolls as boxes change.
#[component]
pub fn Tree13() -> Element {
    let tree = use_tree_with(tree_config(), tree_features());
    let state = tree.state();
    let on_count = on_count_of(&state.checked_items);
    let summary = summary_of(on_count);
    let rolled_count = on_count as f64;
    let spoken = format!("Push notifications: {summary}");

    rsx! {
        div { class: "relative flex w-full flex-col gap-2",
            div { class: "flex items-baseline justify-between gap-2",
                h3 { class: "truncate text-[13px] font-medium", "Push notifications" }
                WordRoll { text: summary, value: rolled_count, class: SUMMARY }
            }
            Tree { tree, aria_label: NOTIFICATIONS.name,
                TreeRows { tree, label: name_row, trailing: item_checkbox }
            }
            LiveRegion { message: spoken }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

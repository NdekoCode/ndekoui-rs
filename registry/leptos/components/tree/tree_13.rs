use leptos::prelude::*;
use ndekoui_leptos::tree::{TreeConfig, TreeFeatures, TreeItemInstance};

use super::parts::item_checkbox::ItemCheckbox;
use super::parts::tree_data::{Branch, BranchItem, branch_config, count_in, leaf_ids_of};
use super::parts::tree_rows::TreeRows;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::tree::{Tree, TreeItemLabel, use_tree_with};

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

fn item_checkbox(item: TreeItemInstance) -> AnyView {
    view! { <ItemCheckbox item=item /> }.into_any()
}

fn name_row(_item: TreeItemInstance) -> AnyView {
    view! { <TreeItemLabel /> }.into_any()
}

/// A checkbox at the end of each row, folders following their items, and a
/// count that rolls as boxes change.
#[component]
pub fn Tree13() -> impl IntoView {
    let tree = use_tree_with(tree_config(), tree_features());
    let on_count = Signal::derive(move || {
        let state = tree.state();
        on_count_of(&state.checked_items)
    });
    let summary = Signal::derive(move || summary_of(on_count.get()));
    let rolled_count = Signal::derive(move || on_count.get() as f64);
    let spoken = Signal::derive(move || format!("Push notifications: {}", summary.get()));

    view! {
        <div class="relative flex w-full flex-col gap-2">
            <div class="flex items-baseline justify-between gap-2">
                <h3 class="truncate text-[13px] font-medium">"Push notifications"</h3>
                <WordRoll text=summary value=rolled_count class=SUMMARY />
            </div>
            <Tree tree=tree aria_label=NOTIFICATIONS.name>
                <TreeRows tree=tree label=name_row trailing=item_checkbox />
            </Tree>
            <LiveRegion message=spoken />
        </div>
    }
}

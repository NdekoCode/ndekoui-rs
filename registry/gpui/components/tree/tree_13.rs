use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tree::{TreeConfig, TreeFeatures, TreeItemInstance};

use crate::components::core::word_roll::WordRoll;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::tree::{Tree, TreeItemLabel, use_tree_with};

use super::parts::item_checkbox::ItemCheckbox;
use super::parts::tree_data::{Branch, BranchItem, branch_config, count_in, leaf_ids_of};
use super::parts::tree_rows::TreeRows;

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

fn summary_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
}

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

fn item_checkbox(item: TreeItemInstance) -> AnyElement {
    ItemCheckbox::new(item).into_any_element()
}

fn name_row(_item: TreeItemInstance) -> AnyElement {
    TreeItemLabel::new().into_any_element()
}

pub struct Tree13 {
    key: Key,
}

component!(Tree13);
ndekoui_gpui::default_new!(Tree13);

#[allow(dead_code)]
impl Tree13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tree13 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tree = use_tree_with(window, cx, tree_config(), tree_features());
        let state = tree.state();
        let on_count = on_count_of(&state.checked_items);
        let summary = summary_of(on_count);
        let rolled_count = on_count as f64;
        let spoken = format!("Push notifications: {summary}");

        div()
            .look(Look::new().relative().flex().w_full().flex_col().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Push notifications"),
                    )
                    .child(
                        WordRoll::new()
                            .look(summary_look())
                            .text(summary)
                            .value(rolled_count),
                    ),
            )
            .child(
                Tree::new()
                    .tree(tree)
                    .aria_label(NOTIFICATIONS.name)
                    .child(TreeRows::new(tree, name_row).trailing(item_checkbox)),
            )
            .child(LiveRegion::new().message(spoken))
    }
}

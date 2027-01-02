use ndekoui_gpui::icons::FileTextIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tree::{TreeConfig, TreeFeatures, TreeItemInstance};

use crate::components::core::word_roll::WordRoll;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::tree::{Tree, TreeItemLabel, use_tree_with};

use super::parts::item_checkbox::ItemCheckbox;
use super::parts::tree_data::{Branch, BranchItem, branch_config, count_in, leaf_ids_of};
use super::parts::tree_glyphs::entry_glyph;
use super::parts::tree_rows::TreeRows;

static PATIENT_FILE: Branch = Branch {
    id: "patient-file",
    name: "Juniper Health patient file",
    children: &[
        Branch {
            id: "referral",
            name: "Referral",
            children: &[
                Branch {
                    id: "referral-letter",
                    name: "Referral letter",
                    children: &[],
                },
                Branch {
                    id: "insurer-approval",
                    name: "Insurer approval",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "lab-results",
            name: "Lab results",
            children: &[
                Branch {
                    id: "blood-panel-march",
                    name: "Blood panel, March",
                    children: &[],
                },
                Branch {
                    id: "blood-panel-june",
                    name: "Blood panel, June",
                    children: &[],
                },
                Branch {
                    id: "imaging",
                    name: "Imaging",
                    children: &[
                        Branch {
                            id: "knee-x-ray",
                            name: "Knee X-ray",
                            children: &[],
                        },
                        Branch {
                            id: "radiology-report",
                            name: "Radiology report",
                            children: &[],
                        },
                    ],
                },
            ],
        },
        Branch {
            id: "visit-notes",
            name: "Visit notes",
            children: &[
                Branch {
                    id: "first-assessment",
                    name: "First assessment",
                    children: &[],
                },
                Branch {
                    id: "six-week-review",
                    name: "Six-week review",
                    children: &[],
                },
            ],
        },
    ],
};

const OPEN_AT_START: [&str; 2] = ["lab-results", "imaging"];

const SHARED_AT_START: [&str; 2] = ["blood-panel-march", "blood-panel-june"];

fn share_label_of(document_count: usize) -> String {
    if document_count == 0 {
        return "No document to share".to_string();
    }
    if document_count == 1 {
        return "1 document to share".to_string();
    }
    format!("{document_count} documents to share")
}

fn document_count_of(checked_items: &[String]) -> usize {
    let document_ids = leaf_ids_of(&PATIENT_FILE);
    count_in(&document_ids, checked_items)
}

fn tree_config() -> TreeConfig<BranchItem> {
    let mut config = branch_config(&PATIENT_FILE, &OPEN_AT_START);
    let shared_ids = SHARED_AT_START
        .iter()
        .map(|document_id| document_id.to_string());
    config.initial_state.checked_items = shared_ids.collect();
    config
}

fn tree_features() -> TreeFeatures {
    TreeFeatures {
        selection: true,
        can_check_folders: true,
        ..TreeFeatures::default()
    }
}

fn item_checkbox(item: TreeItemInstance) -> AnyElement {
    ItemCheckbox::new(item).into_any_element()
}

fn record_row(item: TreeItemInstance) -> AnyElement {
    let is_folder = item.is_folder();
    let name = item.name();
    TreeItemLabel::new()
        .child(entry_glyph(is_folder, FileTextIcon))
        .child(div().look(Look::new().truncate()).child(name))
        .into_any_element()
}

pub struct Tree15 {
    key: Key,
}

component!(Tree15);
ndekoui_gpui::default_new!(Tree15);

#[allow(dead_code)]
impl Tree15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tree15 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tree = use_tree_with(window, cx, tree_config(), tree_features());
        let state = tree.state();
        let document_count = document_count_of(&state.checked_items);
        let share_label = share_label_of(document_count);
        let rolled_count = document_count as f64;

        div()
            .look(Look::new().relative().flex().w_full().flex_col().gap_2())
            .child(
                Tree::new().tree(tree).aria_label(PATIENT_FILE.name).child(
                    TreeRows::new(tree, record_row)
                        .leading(item_checkbox)
                        .has_guides(true),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(
                        WordRoll::new()
                            .text(share_label.clone())
                            .value(rolled_count),
                    ),
            )
            .child(LiveRegion::new().message(share_label))
    }
}

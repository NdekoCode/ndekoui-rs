use dioxus::prelude::*;
use ndekoui_dioxus::icons::FileTextIcon;
use ndekoui_dioxus::tree::{TreeConfig, TreeFeatures, TreeItemInstance};

use self::parts::item_checkbox::ItemCheckbox;
use self::parts::tree_data::{Branch, BranchItem, branch_config, count_in, leaf_ids_of};
use self::parts::tree_glyphs::entry_glyph;
use self::parts::tree_rows::TreeRows;
use crate::components::motion_word_roll::WordRoll;
use crate::components::live_region::LiveRegion;
use crate::components::tree::{Tree, TreeItemLabel, use_tree_with};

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

/// Checking a folder checks the folder itself too.
fn tree_features() -> TreeFeatures {
    TreeFeatures {
        selection: true,
        can_check_folders: true,
        ..TreeFeatures::default()
    }
}

fn item_checkbox(item: TreeItemInstance) -> Element {
    rsx! {
        ItemCheckbox { item }
    }
}

fn record_row(item: TreeItemInstance) -> Element {
    let is_folder = item.is_folder();
    let name = item.name();
    rsx! {
        TreeItemLabel {
            {entry_glyph(is_folder, FileTextIcon)}
            span { class: "truncate", "{name}" }
        }
    }
}

/// Checking a folder checks it and everything inside it, and the number of
/// documents rolls to the new total.
#[component]
pub fn Tree15() -> Element {
    let tree = use_tree_with(tree_config(), tree_features());
    let state = tree.state();
    let document_count = document_count_of(&state.checked_items);
    let share_label = share_label_of(document_count);
    let rolled_count = document_count as f64;

    rsx! {
        div { class: "relative flex w-full flex-col gap-2",
            Tree { tree, aria_label: PATIENT_FILE.name,
                TreeRows {
                    tree,
                    label: record_row,
                    leading: item_checkbox,
                    has_guides: true,
                }
            }
            p { class: "text-muted-foreground text-xs tabular-nums",
                WordRoll { text: share_label.clone(), value: rolled_count }
            }
            LiveRegion { message: share_label }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

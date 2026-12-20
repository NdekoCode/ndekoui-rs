use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::SearchIcon;
use ndekoui_dioxus::tree::{TreeFeatures, TreeInstance, TreeItemInstance};

use self::parts::tree_data::{Branch, branch_config, folder_ids_of, parent_of};
use self::parts::tree_glyphs::folder_glyph;
use self::parts::tree_rows::TreeRows;
use crate::components::chat_motion::Swap;
use crate::components::input::Input;
use crate::components::live_region::LiveRegion;
use crate::components::tree::{Tree, TreeItemLabel, use_tree_with};

/// The folders open before a search, kept until the field is cleared or
/// left.
type OpenBeforeSearch = Signal<Option<Vec<String>>>;

static SAVED_REPLIES: Branch = Branch {
    id: "saved-replies",
    name: "Oatfield saved replies",
    children: &[
        Branch {
            id: "orders",
            name: "Orders",
            children: &[
                Branch {
                    id: "order-status",
                    name: "Where is my order",
                    children: &[],
                },
                Branch {
                    id: "delivery-day",
                    name: "Change the delivery day",
                    children: &[],
                },
                Branch {
                    id: "late-order",
                    name: "Late order apology",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "refunds",
            name: "Refunds",
            children: &[
                Branch {
                    id: "damaged-bag",
                    name: "Damaged bag",
                    children: &[],
                },
                Branch {
                    id: "refund-timing",
                    name: "Refund timing",
                    children: &[],
                },
                Branch {
                    id: "refund-to-gift-card",
                    name: "Refund to a gift card",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "subscriptions",
            name: "Subscriptions",
            children: &[
                Branch {
                    id: "skip-a-week",
                    name: "Skip a week",
                    children: &[],
                },
                Branch {
                    id: "pause-or-cancel",
                    name: "Pause or cancel",
                    children: &[],
                },
                Branch {
                    id: "box-size",
                    name: "Change the box size",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "allergens",
            name: "Allergens",
            children: &[],
        },
    ],
};

const OPEN_AT_START: [&str; 1] = ["orders"];

/// The arrow keys walk the matches while the caret stays in the field: the
/// match they are on is the stronger one.
const CURRENT_MATCH: &str = "[[data-search-match=true][data-focus=true]_&]:bg-warning/30";

const MATCH_COUNT: &str = "text-muted-foreground pointer-events-none absolute inset-y-0 end-2.5 flex items-center text-xs tabular-nums";

const SEARCH_MARK: &str =
    "text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2";

fn ancestor_ids_of(row_id: &str) -> Vec<String> {
    let mut ancestor_ids = Vec::new();
    let mut parent = parent_of(&SAVED_REPLIES, row_id);
    while let Some(branch) = parent {
        ancestor_ids.push(branch.id.to_string());
        parent = parent_of(&SAVED_REPLIES, branch.id);
    }
    ancestor_ids
}

fn match_label_of(query: &str, match_count: usize) -> String {
    if query.is_empty() {
        return String::new();
    }
    if match_count == 0 {
        return "No match".to_string();
    }
    if match_count == 1 {
        return "1 match".to_string();
    }
    format!("{match_count} matches")
}

fn spoken_matches_of(query: &str, match_count: usize) -> String {
    if query.is_empty() {
        return String::new();
    }
    if match_count == 0 {
        return format!("No reply matches {query}");
    }
    if match_count == 1 {
        return format!("1 reply matches {query}");
    }
    format!("{match_count} replies match {query}")
}

/// The folders open before the search, with the path to the focused row,
/// once the field is cleared.
fn restored_ids_of(saved_ids: Vec<String>, tree: TreeInstance) -> Vec<String> {
    let focused_row = tree.focused_item();
    let focused_id = focused_row.map(|row| row.id()).unwrap_or_default();
    let mut restored_ids = saved_ids;
    for ancestor_id in ancestor_ids_of(&focused_id) {
        let is_known = restored_ids.contains(&ancestor_id);
        if !is_known {
            restored_ids.push(ancestor_id);
        }
    }
    restored_ids
}

fn open_every_folder(tree: TreeInstance, mut open_before_search: OpenBeforeSearch) {
    let has_saved = open_before_search.peek().is_some();
    if !has_saved {
        let state = tree.state();
        open_before_search.set(Some(state.expanded_items));
    }
    let folder_ids = folder_ids_of(&SAVED_REPLIES);
    tree.set_expanded_items(folder_ids);
}

fn restore_folders(tree: TreeInstance, mut open_before_search: OpenBeforeSearch) {
    let saved = open_before_search.peek().clone();
    let Some(saved_ids) = saved else {
        return;
    };
    let restored_ids = restored_ids_of(saved_ids, tree);
    tree.set_expanded_items(restored_ids);
    open_before_search.set(None);
}

fn type_query(tree: TreeInstance, open_before_search: OpenBeforeSearch, value: String) {
    let is_cleared = value.is_empty();
    tree.set_search(value);
    if is_cleared {
        restore_folders(tree, open_before_search);
        return;
    }
    open_every_folder(tree, open_before_search);
}

fn reply_row(item: TreeItemInstance) -> Element {
    let is_folder = item.is_folder();
    let name = item.name();
    rsx! {
        TreeItemLabel { class: CURRENT_MATCH,
            if is_folder {
                {folder_glyph()}
            }
            span { class: "truncate", "{name}" }
        }
    }
}

/// Typing in the field or on a row searches the replies, opens every
/// folder, and counts the matches at the end of the field.
#[component]
pub fn Tree07() -> Element {
    let mut open_before_search: OpenBeforeSearch = use_signal(|| None);
    let open_on_search = move |tree: TreeInstance| open_every_folder(tree, open_before_search);
    let features = TreeFeatures {
        selection: true,
        expand_all: true,
        search: true,
        on_open_search: Some(Rc::new(open_on_search)),
        ..TreeFeatures::default()
    };
    let config = branch_config(&SAVED_REPLIES, &OPEN_AT_START);
    let tree = use_tree_with(config, features);
    let query = tree.search_value();
    let match_count = tree.search_match_count();
    let match_label = match_label_of(&query, match_count);
    let spoken_matches = spoken_matches_of(&query, match_count);

    rsx! {
        div { class: "relative flex w-full flex-col gap-2",
            div { class: "relative",
                Input {
                    value: query,
                    on_value_change: move |value: String| type_query(tree, open_before_search, value),
                    // Leaving the field keeps every folder open: a click on
                    // a match must find its row where it was.
                    onblur: move |_| {
                        tree.close_search();
                        open_before_search.set(None);
                    },
                    onkeydown: move |event: KeyboardEvent| tree.on_search_key_down(&event),
                    onmounted: move |event: MountedEvent| tree.register_search_input(event.data()),
                    r#type: "search",
                    placeholder: "Search replies",
                    aria_label: "Search replies",
                    class: "ps-8 pe-20",
                }
                SearchIcon { class: SEARCH_MARK }
                span { "aria-hidden": "true", class: MATCH_COUNT,
                    Swap { swap_key: match_label.clone(), "{match_label}" }
                }
            }
            Tree { tree, aria_label: SAVED_REPLIES.name,
                TreeRows { tree, label: reply_row }
            }
            LiveRegion { message: spoken_matches }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

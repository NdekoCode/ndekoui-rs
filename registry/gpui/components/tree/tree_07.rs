use std::rc::Rc;

use gpui::{FocusHandle, KeyDownEvent};
use ndekoui_gpui::icons::SearchIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tree::{TreeFeatures, TreeInstance, TreeItemInstance};

use crate::components::ui::chat_motion::Swap;
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::tree::{Tree, TreeItemLabel, use_tree_with};

use super::parts::tree_data::{Branch, branch_config, folder_ids_of, parent_of};
use super::parts::tree_glyphs::folder_glyph;
use super::parts::tree_rows::TreeRows;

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

fn current_match_look() -> Look {
    let tint = theme().warning.opacity(0.3);
    Look::new().bg(tint).hover(move |look| look.bg(tint))
}

fn match_count_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .pointer_events_none()
        .absolute()
        .top_0()
        .bottom_0()
        .right_2p5()
        .flex()
        .items_center()
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
}

fn search_mark_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .pointer_events_none()
        .absolute()
        .left_2p5()
        .top_1_2()
        .size_4()
        .translate_y(relative(-0.5))
}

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

fn open_every_folder(tree: TreeInstance, open_before_search: OpenBeforeSearch) {
    let has_saved = open_before_search.peek().is_some();
    if !has_saved {
        let state = tree.state();
        open_before_search.set(Some(state.expanded_items));
    }
    let folder_ids = folder_ids_of(&SAVED_REPLIES);
    tree.set_expanded_items(folder_ids);
}

fn restore_folders(tree: TreeInstance, open_before_search: OpenBeforeSearch) {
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

fn reply_row(item: TreeItemInstance) -> AnyElement {
    let is_folder = item.is_folder();
    let name = item.name();
    let is_current_match = item.is_matching_search() && item.is_focused();
    let look = match is_current_match {
        true => current_match_look(),
        false => Look::new(),
    };
    TreeItemLabel::new()
        .look(look)
        .when(is_folder, |parent| parent.child(folder_glyph()))
        .child(div().look(Look::new().truncate()).child(name))
        .into_any_element()
}

pub struct Tree07 {
    key: Key,
}

component!(Tree07);
ndekoui_gpui::default_new!(Tree07);

#[allow(dead_code)]
impl Tree07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tree07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let open_before_search: OpenBeforeSearch = use_signal(window, cx, || None);
        let open_on_search = {
            let open_before_search = open_before_search.clone();
            move |tree: TreeInstance| open_every_folder(tree, open_before_search)
        };
        let features = TreeFeatures {
            selection: true,
            expand_all: true,
            search: true,
            on_open_search: Some(Rc::new(open_on_search)),
            ..TreeFeatures::default()
        };
        let config = branch_config(&SAVED_REPLIES, &OPEN_AT_START);
        let tree = use_tree_with(window, cx, config, features);
        let query = tree.search_value();
        let match_count = tree.search_match_count();
        let match_label = match_label_of(&query, match_count);
        let spoken_matches = spoken_matches_of(&query, match_count);

        div()
            .look(Look::new().relative().flex().w_full().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        Input::new()
                            .look(Look::new().pl_8().pr_20())
                            .value(query)
                            .on_value_change({
                                let open_before_search = open_before_search.clone();
                                let tree = tree.clone();
                                move |value: String| type_query(tree, open_before_search, value)
                            })
                            .on_blur({
                                let tree = tree.clone();
                                move |_| {
                                    tree.close_search();
                                    open_before_search.set(None);
                                }
                            })
                            .on_key_down({
                                let tree = tree.clone();
                                move |event: KeyDownEvent| tree.on_search_key_down(&event)
                            })
                            .on_mounted({
                                let tree = tree.clone();
                                move |event: FocusHandle| tree.register_search_input(event)
                            })
                            .r#type("search")
                            .placeholder("Search replies")
                            .aria_label("Search replies"),
                    )
                    .child(SearchIcon::new().look(search_mark_look()))
                    .child(
                        div().look(match_count_look()).child(
                            Swap::new()
                                .swap_key(match_label.clone())
                                .content(move || match_label.clone()),
                        ),
                    ),
            )
            .child(
                Tree::new()
                    .tree(tree)
                    .aria_label(SAVED_REPLIES.name)
                    .child(TreeRows::new(tree, reply_row)),
            )
            .child(LiveRegion::new().message(spoken_matches))
    }
}

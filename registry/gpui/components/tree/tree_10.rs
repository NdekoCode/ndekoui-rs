use ndekoui_gpui::icons::{ListCollapseIcon, ListTreeIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tree::{TreeFeatures, TreeItemInstance};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::tree::{Tree, TreeItemLabel, use_tree_with};

use super::parts::tree_data::{Branch, branch_config};
use super::parts::tree_glyphs::folder_glyph;
use super::parts::tree_rows::TreeRows;

static CATALOGUE: Branch = Branch {
    id: "catalogue",
    name: "Pinecrest catalogue",
    children: &[
        Branch {
            id: "camping",
            name: "Camping",
            children: &[
                Branch {
                    id: "tents",
                    name: "Tents",
                    children: &[
                        Branch {
                            id: "two-person-tents",
                            name: "Two-person tents",
                            children: &[],
                        },
                        Branch {
                            id: "family-tents",
                            name: "Family tents",
                            children: &[],
                        },
                        Branch {
                            id: "ultralight-tents",
                            name: "Ultralight tents",
                            children: &[],
                        },
                    ],
                },
                Branch {
                    id: "sleeping-bags",
                    name: "Sleeping bags",
                    children: &[],
                },
                Branch {
                    id: "stoves",
                    name: "Stoves",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "footwear",
            name: "Footwear",
            children: &[
                Branch {
                    id: "trail-shoes",
                    name: "Trail shoes",
                    children: &[],
                },
                Branch {
                    id: "hiking-boots",
                    name: "Hiking boots",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "clothing",
            name: "Clothing",
            children: &[
                Branch {
                    id: "rain-shells",
                    name: "Rain shells",
                    children: &[],
                },
                Branch {
                    id: "base-layers",
                    name: "Base layers",
                    children: &[],
                },
                Branch {
                    id: "socks",
                    name: "Socks",
                    children: &[],
                },
            ],
        },
    ],
};

const OPEN_AT_START: [&str; 2] = ["camping", "tents"];

const SELECTED_AT_START: &str = "family-tents";

fn child_count_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .ml_auto()
        .pl_2()
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
}

fn category_row(row: TreeItemInstance) -> AnyElement {
    let is_group = row.is_folder();
    let child_count = row.children().len();
    let name = row.name();
    TreeItemLabel::new()
        .when(is_group, |parent| parent.child(folder_glyph()))
        .child(div().look(Look::new().truncate()).child(name))
        .when(is_group, |parent| {
            parent.child(
                div()
                    .look(child_count_look())
                    .child(child_count.to_string()),
            )
        })
        .into_any_element()
}

pub struct Tree10 {
    key: Key,
}

component!(Tree10);
ndekoui_gpui::default_new!(Tree10);

#[allow(dead_code)]
impl Tree10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tree10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let notice = use_signal(window, cx, String::new);
        let mut config = branch_config(&CATALOGUE, &OPEN_AT_START);
        config.initial_state.selected_items = vec![SELECTED_AT_START.to_string()];
        let features = TreeFeatures {
            selection: true,
            expand_all: true,
            ..TreeFeatures::default()
        };
        let tree = use_tree_with(window, cx, config, features);
        let open_every_category = {
            let notice = notice.clone();
            let tree = tree.clone();
            move |_| {
                tree.expand_all();
                notice.set("Every category is open".to_string());
            }
        };
        let close_every_category = {
            let notice = notice.clone();
            let tree = tree.clone();
            move |_| {
                tree.collapse_all();
                notice.set("Every category is closed".to_string());
            }
        };

        div()
            .look(Look::new().relative().flex().w_full().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .child(
                        Button::new()
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .on_click(open_every_category)
                            .child(ListTreeIcon::new())
                            .child("Expand all"),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .on_click(close_every_category)
                            .child(ListCollapseIcon::new())
                            .child("Collapse all"),
                    ),
            )
            .child(
                Tree::new()
                    .tree(tree)
                    .aria_label(CATALOGUE.name)
                    .child(TreeRows::new(tree, category_row)),
            )
            .child(LiveRegion::new().message(notice()))
    }
}

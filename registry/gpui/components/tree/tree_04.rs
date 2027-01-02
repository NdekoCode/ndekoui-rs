use ndekoui_gpui::icons::{BookIcon, BookOpenIcon, BookmarkIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tree::TreeItemInstance;

use crate::components::ui::tree::{Tree, TreeItemLabel, use_tree};

use super::parts::tree_data::{Branch, branch_config};
use super::parts::tree_glyphs::opening_glyph;
use super::parts::tree_rows::TreeRows;

static BOOKSHOP: Branch = Branch {
    id: "bookshop",
    name: "Solway Books shelves",
    children: &[
        Branch {
            id: "fiction",
            name: "Fiction",
            children: &[
                Branch {
                    id: "crime",
                    name: "Crime and thrillers",
                    children: &[
                        Branch {
                            id: "nordic-noir",
                            name: "Nordic noir",
                            children: &[],
                        },
                        Branch {
                            id: "cosy-mysteries",
                            name: "Cosy mysteries",
                            children: &[],
                        },
                        Branch {
                            id: "courtroom-drama",
                            name: "Courtroom drama",
                            children: &[],
                        },
                    ],
                },
                Branch {
                    id: "science-fiction",
                    name: "Science fiction",
                    children: &[],
                },
                Branch {
                    id: "short-stories",
                    name: "Short stories",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "non-fiction",
            name: "Non-fiction",
            children: &[
                Branch {
                    id: "history",
                    name: "History",
                    children: &[],
                },
                Branch {
                    id: "travel-writing",
                    name: "Travel writing",
                    children: &[],
                },
                Branch {
                    id: "cookery",
                    name: "Cookery",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "children",
            name: "Children",
            children: &[
                Branch {
                    id: "picture-books",
                    name: "Picture books",
                    children: &[],
                },
                Branch {
                    id: "first-readers",
                    name: "First readers",
                    children: &[],
                },
            ],
        },
    ],
};

const OPEN_AT_START: [&str; 2] = ["fiction", "crime"];

fn chevron_at_the_end_look() -> Look {
    Look::new()
        .flex_row_reverse()
        .unless_in_data("folder=true", |look| look.pl_2())
}

fn shelf_glyph(is_section: bool) -> AnyElement {
    if is_section {
        return opening_glyph(BookIcon, BookOpenIcon);
    }
    BookmarkIcon::new()
        .look(Look::new().text_color(theme().muted_foreground).size_4())
        .into_any_element()
}

fn row_label(item: TreeItemInstance) -> AnyElement {
    let is_section = item.is_folder();
    let name = item.name();
    TreeItemLabel::new()
        .look(chevron_at_the_end_look())
        .child(
            div()
                .look(
                    Look::new()
                        .flex()
                        .min_w_0()
                        .flex_1()
                        .items_center()
                        .gap_1p5(),
                )
                .child(shelf_glyph(is_section))
                .child(div().look(Look::new().truncate()).child(name)),
        )
        .into_any_element()
}

pub struct Tree04 {
    key: Key,
}

component!(Tree04);
ndekoui_gpui::default_new!(Tree04);

#[allow(dead_code)]
impl Tree04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tree04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let config = branch_config(&BOOKSHOP, &OPEN_AT_START);
        let tree = use_tree(window, cx, config);

        Tree::new()
            .look(Look::new().w_full())
            .tree(tree)
            .aria_label(BOOKSHOP.name)
            .child(TreeRows::new(tree, row_label).has_guides(true))
    }
}

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BookIcon, BookOpenIcon, BookmarkIcon};
use ndekoui_dioxus::tree::TreeItemInstance;

use self::parts::tree_data::{Branch, branch_config};
use self::parts::tree_glyphs::opening_glyph;
use self::parts::tree_rows::TreeRows;
use crate::components::tree::{Tree, TreeItemLabel, use_tree};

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

/// The label draws its chevron first: reversing the row sends it to the
/// end, and a shelf without one starts at the edge.
const CHEVRON_AT_THE_END: &str = "flex-row-reverse not-in-data-[folder=true]:ps-2";

fn shelf_glyph(is_section: bool) -> Element {
    if is_section {
        return opening_glyph(BookIcon, BookOpenIcon);
    }
    rsx! {
        BookmarkIcon { class: "text-muted-foreground size-4" }
    }
}

fn row_label(item: TreeItemInstance) -> Element {
    let is_section = item.is_folder();
    let name = item.name();
    rsx! {
        TreeItemLabel { class: CHEVRON_AT_THE_END,
            span { class: "flex min-w-0 flex-1 items-center gap-1.5",
                {shelf_glyph(is_section)}
                span { class: "truncate", "{name}" }
            }
        }
    }
}

/// Shelves of a bookshop: a book icon leads each shelf and opens with it,
/// while the chevron sits at the end of the row.
#[component]
pub fn Tree04() -> Element {
    let config = branch_config(&BOOKSHOP, &OPEN_AT_START);
    let tree = use_tree(config);

    rsx! {
        Tree { tree, aria_label: BOOKSHOP.name, class: "w-full",
            TreeRows { tree, label: row_label, has_guides: true }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

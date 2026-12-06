use leptos::prelude::*;
use ndekoui_leptos::icons::{BookIcon, BookOpenIcon, BookmarkIcon};
use ndekoui_leptos::tree::TreeItemInstance;

use super::parts::tree_data::{Branch, branch_config};
use super::parts::tree_glyphs::opening_glyph;
use super::parts::tree_rows::TreeRows;
use crate::components::ui::tree::{Tree, TreeItemLabel, use_tree};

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

fn shelf_glyph(is_section: bool) -> AnyView {
    if is_section {
        return opening_glyph(BookIcon, BookOpenIcon);
    }
    view! { <BookmarkIcon class="text-muted-foreground size-4" /> }.into_any()
}

fn row_label(item: TreeItemInstance) -> AnyView {
    let is_section = item.is_folder();
    let name = item.name();
    view! {
        <TreeItemLabel class=CHEVRON_AT_THE_END>
            <span class="flex min-w-0 flex-1 items-center gap-1.5">
                {shelf_glyph(is_section)}
                <span class="truncate">{name}</span>
            </span>
        </TreeItemLabel>
    }
    .into_any()
}

/// Shelves of a bookshop: a book icon leads each shelf and opens with it,
/// while the chevron sits at the end of the row.
#[component]
pub fn Tree04() -> impl IntoView {
    let config = branch_config(&BOOKSHOP, &OPEN_AT_START);
    let tree = use_tree(config);

    view! {
        <Tree tree=tree aria_label=BOOKSHOP.name class="w-full">
            <TreeRows tree=tree label=row_label has_guides=true />
        </Tree>
    }
}

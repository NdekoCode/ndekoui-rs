use leptos::prelude::*;
use ndekoui_leptos::icons::{ListCollapseIcon, ListTreeIcon};
use ndekoui_leptos::tree::{TreeFeatures, TreeItemInstance};

use super::parts::tree_data::{Branch, branch_config};
use super::parts::tree_glyphs::folder_glyph;
use super::parts::tree_rows::TreeRows;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::tree::{Tree, TreeItemLabel, use_tree_with};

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

const CHILD_COUNT: &str = "text-muted-foreground ms-auto ps-2 text-xs tabular-nums";

/// A category, a group ending with the number of its children.
fn category_row(row: TreeItemInstance) -> AnyView {
    let is_group = row.is_folder();
    let child_count = row.children().len();
    let name = row.name();
    let glyph = is_group.then(folder_glyph);
    let count = is_group.then(|| view! { <span class=CHILD_COUNT>{child_count}</span> });
    view! {
        <TreeItemLabel>
            {glyph}
            <span class="truncate">{name}</span>
            {count}
        </TreeItemLabel>
    }
    .into_any()
}

/// Two buttons open or close every folder, with the number of children at
/// the end of each row.
#[component]
pub fn Tree10() -> impl IntoView {
    let notice = RwSignal::new(String::new());
    let mut config = branch_config(&CATALOGUE, &OPEN_AT_START);
    config.initial_state.selected_items = vec![SELECTED_AT_START.to_string()];
    let features = TreeFeatures {
        selection: true,
        expand_all: true,
        ..TreeFeatures::default()
    };
    let tree = use_tree_with(config, features);
    let open_every_category = move |_| {
        tree.expand_all();
        notice.set("Every category is open".to_string());
    };
    let close_every_category = move |_| {
        tree.collapse_all();
        notice.set("Every category is closed".to_string());
    };

    view! {
        <div class="relative flex w-full flex-col gap-2">
            <div class="flex flex-wrap items-center gap-2">
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    on_click=open_every_category
                >
                    <ListTreeIcon />
                    "Expand all"
                </Button>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    on_click=close_every_category
                >
                    <ListCollapseIcon />
                    "Collapse all"
                </Button>
            </div>
            <Tree tree=tree aria_label=CATALOGUE.name>
                <TreeRows tree=tree label=category_row />
            </Tree>
            <LiveRegion message=notice />
        </div>
    }
}

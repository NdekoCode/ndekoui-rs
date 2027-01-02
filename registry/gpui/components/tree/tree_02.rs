use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tree::TreeItemInstance;

use crate::components::ui::tree::{Tree, TreeItemLabel, use_tree};

use super::parts::tree_data::{Branch, branch_config};
use super::parts::tree_rows::TreeRows;

static WAREHOUSE: Branch = Branch {
    id: "warehouse",
    name: "Brightmoor Supply warehouse",
    children: &[
        Branch {
            id: "ambient-hall",
            name: "Ambient hall",
            children: &[
                Branch {
                    id: "aisle-01",
                    name: "Aisle 01",
                    children: &[
                        Branch {
                            id: "rack-01-a",
                            name: "Rack 01-A",
                            children: &[],
                        },
                        Branch {
                            id: "rack-01-b",
                            name: "Rack 01-B",
                            children: &[],
                        },
                        Branch {
                            id: "rack-01-c",
                            name: "Rack 01-C",
                            children: &[],
                        },
                    ],
                },
                Branch {
                    id: "aisle-02",
                    name: "Aisle 02",
                    children: &[
                        Branch {
                            id: "rack-02-a",
                            name: "Rack 02-A",
                            children: &[],
                        },
                        Branch {
                            id: "rack-02-b",
                            name: "Rack 02-B",
                            children: &[],
                        },
                    ],
                },
                Branch {
                    id: "mezzanine",
                    name: "Mezzanine",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "cold-room",
            name: "Cold room",
            children: &[
                Branch {
                    id: "chiller-1",
                    name: "Chiller 1",
                    children: &[],
                },
                Branch {
                    id: "chiller-2",
                    name: "Chiller 2",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "dispatch",
            name: "Dispatch",
            children: &[
                Branch {
                    id: "dock-1",
                    name: "Dock 1",
                    children: &[],
                },
                Branch {
                    id: "dock-2",
                    name: "Dock 2",
                    children: &[],
                },
                Branch {
                    id: "returns-cage",
                    name: "Returns cage",
                    children: &[],
                },
            ],
        },
    ],
};

const OPEN_AT_START: [&str; 2] = ["ambient-hall", "aisle-01"];

fn row_label(_item: TreeItemInstance) -> AnyElement {
    TreeItemLabel::new().into_any_element()
}

pub struct Tree02 {
    key: Key,
}

component!(Tree02);
ndekoui_gpui::default_new!(Tree02);

#[allow(dead_code)]
impl Tree02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tree02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let config = branch_config(&WAREHOUSE, &OPEN_AT_START);
        let tree = use_tree(window, cx, config);

        Tree::new()
            .look(Look::new().w_full())
            .tree(tree)
            .aria_label(WAREHOUSE.name)
            .child(TreeRows::new(tree, row_label).has_guides(true))
    }
}

use dioxus::prelude::*;
use ndekoui_dioxus::tree::TreeItemInstance;

use self::parts::tree_data::{Branch, branch_config};
use self::parts::tree_rows::TreeRows;
use crate::components::tree::{Tree, TreeItemLabel, use_tree};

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

fn row_label(_item: TreeItemInstance) -> Element {
    rsx! {
        TreeItemLabel {}
    }
}

/// Locations of a warehouse, with vertical lines that show which aisle each
/// rack belongs to and grow with the rows as a folder opens.
#[component]
pub fn Tree02() -> Element {
    let config = branch_config(&WAREHOUSE, &OPEN_AT_START);
    let tree = use_tree(config);

    rsx! {
        Tree { tree, aria_label: WAREHOUSE.name, class: "w-full",
            TreeRows { tree, label: row_label, has_guides: true }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

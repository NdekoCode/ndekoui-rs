use dioxus::prelude::*;
use ndekoui_dioxus::icons::FileIcon;
use ndekoui_dioxus::tree::TreeItemInstance;

use self::parts::tree_data::{Branch, branch_config};
use self::parts::tree_glyphs::entry_glyph;
use self::parts::tree_rows::TreeRows;
use crate::components::tree::{Tree, TreeItemLabel, use_tree};

static SHARED_DRIVE: Branch = Branch {
    id: "shared-drive",
    name: "Tidewell Studio shared drive",
    children: &[
        Branch {
            id: "clients",
            name: "Clients",
            children: &[
                Branch {
                    id: "oatfield",
                    name: "Oatfield",
                    children: &[
                        Branch {
                            id: "packaging-brief",
                            name: "Packaging brief.pdf",
                            children: &[],
                        },
                        Branch {
                            id: "label-artwork",
                            name: "Label artwork.zip",
                            children: &[],
                        },
                        Branch {
                            id: "shoot-selects",
                            name: "Shoot selects.zip",
                            children: &[],
                        },
                    ],
                },
                Branch {
                    id: "pinecrest",
                    name: "Pinecrest",
                    children: &[Branch {
                        id: "spring-lookbook",
                        name: "Spring lookbook.pdf",
                        children: &[],
                    }],
                },
            ],
        },
        Branch {
            id: "studio",
            name: "Studio",
            children: &[
                Branch {
                    id: "rate-card",
                    name: "Rate card.pdf",
                    children: &[],
                },
                Branch {
                    id: "holiday-rota",
                    name: "Holiday rota.xlsx",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "templates",
            name: "Templates",
            children: &[
                Branch {
                    id: "proposal",
                    name: "Proposal.docx",
                    children: &[],
                },
                Branch {
                    id: "estimate",
                    name: "Estimate.xlsx",
                    children: &[],
                },
            ],
        },
    ],
};

const OPEN_AT_START: [&str; 2] = ["clients", "oatfield"];

fn row_label(item: TreeItemInstance) -> Element {
    let is_folder = item.is_folder();
    let name = item.name();
    rsx! {
        TreeItemLabel {
            {entry_glyph(is_folder, FileIcon)}
            span { class: "truncate", "{name}" }
        }
    }
}

/// Folders and files with icons, the folder icon opening with its row.
#[component]
pub fn Tree03() -> Element {
    let config = branch_config(&SHARED_DRIVE, &OPEN_AT_START);
    let tree = use_tree(config);

    rsx! {
        Tree { tree, aria_label: SHARED_DRIVE.name, class: "w-full",
            TreeRows { tree, label: row_label, has_guides: true }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

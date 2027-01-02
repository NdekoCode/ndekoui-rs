use ndekoui_gpui::icons::FileIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tree::TreeItemInstance;

use crate::components::ui::tree::{Tree, TreeItemLabel, use_tree};

use super::parts::tree_data::{Branch, branch_config};
use super::parts::tree_glyphs::entry_glyph;
use super::parts::tree_rows::TreeRows;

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

fn row_label(item: TreeItemInstance) -> AnyElement {
    let is_folder = item.is_folder();
    let name = item.name();
    TreeItemLabel::new()
        .child(entry_glyph(is_folder, FileIcon))
        .child(div().look(Look::new().truncate()).child(name))
        .into_any_element()
}

pub struct Tree03 {
    key: Key,
}

component!(Tree03);
ndekoui_gpui::default_new!(Tree03);

#[allow(dead_code)]
impl Tree03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tree03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let config = branch_config(&SHARED_DRIVE, &OPEN_AT_START);
        let tree = use_tree(window, cx, config);

        Tree::new()
            .look(Look::new().w_full())
            .tree(tree)
            .aria_label(SHARED_DRIVE.name)
            .child(TreeRows::new(tree, row_label).has_guides(true))
    }
}

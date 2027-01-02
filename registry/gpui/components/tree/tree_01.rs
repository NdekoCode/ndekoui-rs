use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tree::TreeItemInstance;

use crate::components::ui::tree::{Tree, TreeItemLabel, use_tree};

use super::parts::tree_data::{Branch, branch_config};
use super::parts::tree_rows::TreeRows;

static HELP_CENTER: Branch = Branch {
    id: "help-center",
    name: "Harbor help center",
    children: &[
        Branch {
            id: "getting-started",
            name: "Getting started",
            children: &[
                Branch {
                    id: "create-account",
                    name: "Create your account",
                    children: &[],
                },
                Branch {
                    id: "invite-team",
                    name: "Invite your team",
                    children: &[],
                },
                Branch {
                    id: "import-data",
                    name: "Import your data",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "billing",
            name: "Billing",
            children: &[
                Branch {
                    id: "plans",
                    name: "Plans and seats",
                    children: &[],
                },
                Branch {
                    id: "invoices",
                    name: "Invoices",
                    children: &[
                        Branch {
                            id: "download-invoice",
                            name: "Download an invoice",
                            children: &[],
                        },
                        Branch {
                            id: "billing-address",
                            name: "Change the billing address",
                            children: &[],
                        },
                        Branch {
                            id: "tax-number",
                            name: "Add a tax number",
                            children: &[],
                        },
                    ],
                },
                Branch {
                    id: "refunds",
                    name: "Refunds",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "security",
            name: "Security",
            children: &[
                Branch {
                    id: "two-step",
                    name: "Two-step sign-in",
                    children: &[],
                },
                Branch {
                    id: "single-sign-on",
                    name: "Single sign-on",
                    children: &[],
                },
            ],
        },
    ],
};

const OPEN_AT_START: [&str; 2] = ["billing", "invoices"];

fn row_label(_item: TreeItemInstance) -> AnyElement {
    TreeItemLabel::new().into_any_element()
}

pub struct Tree01 {
    key: Key,
}

component!(Tree01);
ndekoui_gpui::default_new!(Tree01);

#[allow(dead_code)]
impl Tree01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tree01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let config = branch_config(&HELP_CENTER, &OPEN_AT_START);
        let tree = use_tree(window, cx, config);

        Tree::new()
            .look(Look::new().w_full())
            .tree(tree)
            .aria_label(HELP_CENTER.name)
            .child(TreeRows::new(tree, row_label))
    }
}

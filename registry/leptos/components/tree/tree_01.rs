use leptos::prelude::*;
use ndekoui_leptos::tree::TreeItemInstance;

use super::parts::tree_data::{Branch, branch_config};
use super::parts::tree_rows::TreeRows;
use crate::components::ui::tree::{Tree, TreeItemLabel, use_tree};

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

fn row_label(_item: TreeItemInstance) -> AnyView {
    view! { <TreeItemLabel /> }.into_any()
}

/// Help topics in folders that open with a click or the arrow keys, their
/// rows arriving with height and opacity.
#[component]
pub fn Tree01() -> impl IntoView {
    let config = branch_config(&HELP_CENTER, &OPEN_AT_START);
    let tree = use_tree(config);

    view! {
        <Tree tree=tree aria_label=HELP_CENTER.name class="w-full">
            <TreeRows tree=tree label=row_label />
        </Tree>
    }
}

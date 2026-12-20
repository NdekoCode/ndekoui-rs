use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::use_travel_group;

use super::account_menu::AccountMenu;
use super::data::{NavGroup, PageId, Person, Workspace};
use super::sidebar_parts::NavRow;
use super::workspace_switcher::WorkspaceSwitcher;

/// How many things wait on the pages that count them.
#[derive(Clone, Copy, PartialEq)]
pub struct PageCounts {
    pub approvals: usize,
}

fn count_of(counts: PageCounts, page_id: PageId) -> usize {
    if page_id == PageId::Approvals {
        return counts.approvals;
    }
    0
}

/// The sidebar: the workspace, the pages by group with the count of
/// requests that wait, and the account.
#[component]
pub fn AppSidebar(
    workspaces: &'static [Workspace],
    workspace: &'static Workspace,
    groups: &'static [NavGroup],
    active_page_id: PageId,
    counts: PageCounts,
    person: &'static Person,
    class: &'static str,
    on_workspace_change: EventHandler<&'static str>,
    on_navigate: EventHandler<PageId>,
) -> Element {
    let indicator = use_travel_group();
    let classes = cn(&["flex min-h-0 flex-col gap-3", class]);
    rsx! {
        div { class: classes,
            WorkspaceSwitcher {
                workspaces,
                current: workspace,
                on_select: on_workspace_change,
            }
            nav {
                aria_label: "Main",
                class: "-mx-2 flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-2",
                for group in groups.iter() {
                    div { key: "{group.id}", class: "flex flex-col gap-0.5",
                        if let Some(label) = group.label {
                            p { class: "text-muted-foreground flex h-6 items-center px-2 text-xs font-medium",
                                "{label}"
                            }
                        }
                        ul { class: "flex flex-col gap-px",
                            for item in group.items.iter() {
                                NavRow {
                                    key: "{item.label}",
                                    item,
                                    is_active: item.id == active_page_id,
                                    indicator,
                                    count: count_of(counts, item.id),
                                    on_select: on_navigate,
                                }
                            }
                        }
                    }
                }
            }
            AccountMenu { person }
        }
    }
}

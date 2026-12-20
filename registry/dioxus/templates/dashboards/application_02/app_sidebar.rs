use dioxus::prelude::*;
use ndekoui_dioxus::icons::LayoutIcon;
use ndekoui_dioxus::motion::use_travel_group;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::account_menu::AccountMenu;
use super::data::{NavGroup, PageId, Person, Workspace};
use super::search_palette::SearchTrigger;
use super::sidebar_parts::{EntityTile, NavRow};
use super::workspace_switcher::WorkspaceSwitcher;

/// The heading of a group of pages: the team with its tile, or the group's name.
#[component]
fn GroupLabel(group: &'static NavGroup) -> Element {
    if let Some(team) = group.team {
        return rsx! {
            p { class: "text-muted-foreground flex h-6 items-center gap-2 px-2 text-xs font-medium",
                EntityTile { entity: team }
                "{team.name}"
            }
        };
    }
    let Some(label) = group.label else {
        return rsx! {};
    };
    rsx! {
        p { class: "text-muted-foreground flex h-6 items-center px-2 text-xs font-medium",
            "{label}"
        }
    }
}

/// The sidebar: the workspace, search, the reports by group, and the account. It hides only
/// where it can be shown again.
#[component]
pub fn AppSidebar(
    workspaces: &'static [Workspace],
    workspace: &'static Workspace,
    on_workspace_change: EventHandler<&'static str>,
    groups: &'static [NavGroup],
    active_page_id: PageId,
    person: &'static Person,
    on_navigate: EventHandler<PageId>,
    on_open_search: EventHandler<()>,
    on_hide: Option<EventHandler<()>>,
) -> Element {
    let indicator = use_travel_group();
    rsx! {
        div { class: "flex h-full min-h-0 flex-col gap-3",
            div { class: "flex flex-col gap-2",
                div { class: "flex items-center gap-1",
                    WorkspaceSwitcher {
                        workspaces,
                        current: workspace,
                        on_select: on_workspace_change,
                    }
                    if let Some(on_hide) = on_hide {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            aria_label: "Hide sidebar",
                            onclick: move |_| on_hide.call(()),
                            class: "text-muted-foreground",
                            LayoutIcon {}
                        }
                    }
                }
                div { class: "flex items-center",
                    SearchTrigger { on_open: on_open_search }
                }
            }
            nav {
                aria_label: "Main",
                class: "-mx-2 flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-2",
                for group in groups.iter() {
                    div { key: "{group.id}", class: "flex flex-col gap-0.5",
                        GroupLabel { group }
                        ul { class: "flex flex-col gap-px",
                            for item in group.items.iter() {
                                NavRow {
                                    key: "{item.label}",
                                    item,
                                    is_active: item.id == active_page_id,
                                    indicator,
                                    count: 0,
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

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{LayoutSlide, use_travel_group};

use super::account_menu::AccountMenu;
use super::data::{NavGroup, PageId, Person, Workspace};
use super::quick_create_menu::{CreateKind, QuickCreateMenu};
use super::search_palette::SearchTrigger;
use super::sidebar_parts::{EntityTile, NavRow};
use super::workspace_switcher::WorkspaceSwitcher;

/// How many things wait on the pages that count them.
#[derive(Clone, Copy, PartialEq)]
pub struct PageCounts {
    pub inbox: usize,
    pub my_tasks: usize,
    pub team_tasks: usize,
}

fn count_of(counts: PageCounts, page_id: PageId) -> usize {
    match page_id {
        PageId::Inbox => counts.inbox,
        PageId::MyTasks => counts.my_tasks,
        PageId::TeamTasks => counts.team_tasks,
        _ => 0,
    }
}

fn label_text_of(group: &NavGroup) -> Option<&'static str> {
    if let Some(team) = group.team {
        return Some(team.name);
    }
    group.label
}

fn label_class_of(is_collapsed: bool) -> &'static str {
    if is_collapsed {
        return "truncate sr-only";
    }
    "truncate"
}

fn tools_class_of(is_collapsed: bool) -> &'static str {
    if is_collapsed {
        return "flex gap-2 flex-col";
    }
    "flex gap-2"
}

/// The heading of a group of pages: the team with its tile, or the group's name. On the rail
/// only the tile shows; the name stays for screen readers.
#[component]
fn GroupLabel(group: &'static NavGroup, is_collapsed: bool) -> Element {
    let Some(label_text) = label_text_of(group) else {
        return rsx! {};
    };
    let label_class = label_class_of(is_collapsed);
    rsx! {
        p { class: "text-muted-foreground flex h-6 items-center gap-2 px-2 text-xs font-medium",
            if let Some(team) = group.team {
                EntityTile { entity: team }
            }
            span { class: label_class, "{label_text}" }
        }
    }
}

/// The sidebar: the workspace, search and quick create, the pages by group, and the account.
/// Collapsed, it is a rail of icons whose controls slide to their places with `slide`.
#[component]
pub fn AppSidebar(
    workspaces: &'static [Workspace],
    workspace: &'static Workspace,
    on_workspace_change: EventHandler<&'static str>,
    groups: &'static [NavGroup],
    active_page_id: PageId,
    counts: PageCounts,
    person: &'static Person,
    is_collapsed: bool,
    slide: LayoutSlide,
    on_navigate: EventHandler<PageId>,
    on_open_search: EventHandler<()>,
    on_create: EventHandler<CreateKind>,
) -> Element {
    let indicator = use_travel_group();
    let tools_class = tools_class_of(is_collapsed);
    rsx! {
        div { class: "flex h-full min-h-0 flex-col gap-3",
            div { class: "flex flex-col gap-2",
                div {
                    class: "flex",
                    "data-ndekoui-slide-item": slide.mark(),
                    onmounted: move |event| slide.on_mounted(event),
                    WorkspaceSwitcher {
                        workspaces,
                        current: workspace,
                        is_collapsed,
                        on_select: on_workspace_change,
                    }
                }
                div { class: tools_class,
                    div {
                        class: "flex min-w-0 flex-1",
                        "data-ndekoui-slide-item": slide.mark(),
                        onmounted: move |event| slide.on_mounted(event),
                        SearchTrigger { is_collapsed, on_open: on_open_search }
                    }
                    div {
                        class: "flex",
                        "data-ndekoui-slide-item": slide.mark(),
                        onmounted: move |event| slide.on_mounted(event),
                        QuickCreateMenu { is_collapsed, on_create }
                    }
                }
            }
            nav {
                aria_label: "Main",
                class: "-mx-2 flex min-h-0 flex-1 flex-col gap-4 overflow-x-hidden overflow-y-auto px-2",
                "data-ndekoui-slide-item": slide.mark(),
                onmounted: move |event| slide.on_mounted(event),
                for group in groups.iter() {
                    div { key: "{group.id}", class: "flex flex-col gap-0.5",
                        GroupLabel { group, is_collapsed }
                        ul { class: "flex flex-col gap-px",
                            for item in group.items.iter() {
                                NavRow {
                                    key: "{item.label}",
                                    item,
                                    is_active: item.id == active_page_id,
                                    is_collapsed,
                                    indicator,
                                    count: count_of(counts, item.id),
                                    on_select: on_navigate,
                                }
                            }
                        }
                    }
                }
            }
            AccountMenu { person, is_collapsed }
        }
    }
}

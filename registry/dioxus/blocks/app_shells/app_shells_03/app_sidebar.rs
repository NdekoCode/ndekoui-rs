use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowLeftIcon;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
    use_travel_group,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use super::account_menu::AccountMenu;
use super::data::{NAV_GROUPS, NavGroup, PageId, SETTINGS_GROUPS, Workspace};
use super::quick_create_menu::{CreateKind, QuickCreateMenu};
use super::search_palette::SearchTrigger;
use super::sidebar_parts::{EntityTile, NAV_ROW, NavRow};
use super::workspace_switcher::WorkspaceSwitcher;

/// How many things wait on the pages that count them.
#[derive(Clone, Copy, PartialEq)]
pub struct PageCounts {
    pub inbox: usize,
    pub my_tasks: usize,
    pub team_tasks: usize,
}

/// Which pages the sidebar lists: the app's, or the settings'.
#[derive(Clone, Copy, PartialEq)]
pub enum SidebarMode {
    App,
    Settings,
}

const MODE_SHIFT_PX: f64 = 12.0;

const MODE_TRANSITION: Transition = Transition::tween(0.22, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_MOTION: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: MODE_TRANSITION,
    delay: 0.0,
    exit_transition: MODE_TRANSITION,
    exit_delay: 0.0,
};

/// The settings pages belong to the settings mode; every other page to the app.
pub fn mode_of(page_id: PageId) -> SidebarMode {
    let is_settings_page = matches!(
        page_id,
        PageId::SettingsProfile
            | PageId::SettingsPreferences
            | PageId::SettingsNotifications
            | PageId::SettingsTeamGeneral
            | PageId::SettingsTeamMembers
            | PageId::SettingsStatuses
            | PageId::SettingsLabels
    );
    if is_settings_page {
        return SidebarMode::Settings;
    }
    SidebarMode::App
}

fn nav_label_of(mode: SidebarMode) -> &'static str {
    if mode == SidebarMode::Settings {
        return "Settings";
    }
    "Main"
}

/// Each mode keys its list by its label.
fn mode_key_of(mode: &SidebarMode) -> &'static str {
    nav_label_of(*mode)
}

/// Settings come in from the right and the app from the left.
fn direction_of(mode: SidebarMode) -> f64 {
    if mode == SidebarMode::Settings {
        return 1.0;
    }
    -1.0
}

fn groups_of(mode: SidebarMode) -> &'static [NavGroup] {
    if mode == SidebarMode::Settings {
        return SETTINGS_GROUPS;
    }
    NAV_GROUPS
}

/// The new list slides in from the side of its mode while the old one slides out the other way;
/// under reduced motion they only fade. Both follow the current mode, as React's `custom` does.
fn mode_motion_of(should_reduce_motion: bool, mode: SidebarMode) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_MOTION;
    }
    let offset = direction_of(mode) * MODE_SHIFT_PX;
    PresenceMotion {
        initial: Target {
            opacity: Some(0.0),
            x: Some(offset),
            ..Target::NONE
        },
        animate: Target {
            opacity: Some(1.0),
            x: Some(0.0),
            ..Target::NONE
        },
        exit: Target {
            opacity: Some(0.0),
            x: Some(-offset),
            ..Target::NONE
        },
        transition: MODE_TRANSITION,
        delay: 0.0,
        exit_transition: MODE_TRANSITION,
        exit_delay: 0.0,
    }
}

fn count_of(counts: PageCounts, page_id: PageId) -> usize {
    match page_id {
        PageId::Inbox => counts.inbox,
        PageId::MyTasks => counts.my_tasks,
        PageId::TeamTasks => counts.team_tasks,
        _ => 0,
    }
}

/// The heading of a group of pages: the team with its tile, or the group's name.
#[component]
fn GroupLabel(group: &'static NavGroup, team_name: String) -> Element {
    if let Some(team) = group.team {
        let seed = team_name.clone();
        return rsx! {
            p { class: "text-muted-foreground flex h-6 items-center gap-2 px-2 text-xs font-medium",
                EntityTile { name: seed, color: team.color }
                span { class: "truncate", "{team_name}" }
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

/// The pages of one mode, with the way back to the app in settings. A leaving list keeps the
/// highlight of its own last page while it slides out.
#[component]
fn ModeNav(
    mode: SidebarMode,
    presence: PresenceRow,
    motion: PresenceMotion,
    team_name: String,
    active_page_id: PageId,
    counts: PageCounts,
    on_navigate: EventHandler<PageId>,
    on_back_to_app: EventHandler<()>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let indicator = use_travel_group();
    let mut last_page_id = use_hook(|| CopyValue::new(active_page_id));
    let is_own_page = mode_of(active_page_id) == mode;
    if is_own_page {
        last_page_id.set(active_page_id);
    }
    let shown_page_id = last_page_id.cloned();
    let is_settings_mode = mode == SidebarMode::Settings;
    let groups = groups_of(mode);
    rsx! {
        nav {
            aria_label: nav_label_of(mode),
            class: "flex flex-col gap-4",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            if is_settings_mode {
                button {
                    r#type: "button",
                    onclick: move |_| on_back_to_app.call(()),
                    class: NAV_ROW,
                    ArrowLeftIcon {}
                    span { class: "relative min-w-0 flex-1 truncate", "Back to app" }
                }
            }
            for group in groups.iter() {
                div { key: "{group.id}", class: "flex flex-col gap-0.5",
                    GroupLabel { group, team_name: team_name.clone() }
                    ul { class: "flex flex-col gap-px",
                        for item in group.items.iter() {
                            NavRow {
                                key: "{item.label}",
                                item,
                                is_active: item.id == shown_page_id,
                                indicator,
                                count: count_of(counts, item.id),
                                on_select: on_navigate,
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The sidebar: the workspace, search and quick create, the pages of the app or of its settings,
/// and the account. Switching modes slides one list out and the other in.
#[component]
pub fn AppSidebar(
    mode: SidebarMode,
    workspaces: &'static [Workspace],
    workspace: &'static Workspace,
    on_workspace_change: EventHandler<&'static str>,
    team_name: String,
    active_page_id: PageId,
    counts: PageCounts,
    person_name: String,
    person_role: String,
    on_navigate: EventHandler<PageId>,
    on_back_to_app: EventHandler<()>,
    on_open_search: EventHandler<()>,
    on_create: EventHandler<CreateKind>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = mode_motion_of(should_reduce_motion(), mode);
    let views = use_swap(&mode, mode_key_of);
    let rows = views.rows();
    rsx! {
        div { class: "flex h-full min-h-0 flex-col gap-3",
            div { class: "flex flex-col gap-2",
                WorkspaceSwitcher {
                    workspaces,
                    current: workspace,
                    on_select: on_workspace_change,
                    on_open_settings: move |()| on_navigate.call(PageId::SettingsTeamGeneral),
                }
                div { class: "flex items-center gap-2",
                    SearchTrigger { on_open: on_open_search }
                    QuickCreateMenu { on_create }
                }
            }
            div { class: "-mx-2 flex min-h-0 flex-1 flex-col overflow-x-hidden overflow-y-auto px-2",
                for row in rows {
                    ModeNav {
                        key: "{row.key}",
                        mode: row.item,
                        presence: row.presence,
                        motion,
                        team_name: team_name.clone(),
                        active_page_id,
                        counts,
                        on_navigate,
                        on_back_to_app,
                    }
                }
            }
            AccountMenu {
                name: person_name,
                role: person_role,
                on_open_settings: on_navigate,
            }
        }
    }
}

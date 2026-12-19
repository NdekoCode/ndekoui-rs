use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowLeftIcon;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, TravelGroup, use_row_presence,
    use_swap, use_travel_group,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use super::account_menu::AccountMenu;
use super::data::{NAV_GROUPS, NavGroup, NavItem, PageId, SETTINGS_GROUPS, Workspace};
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

fn group_label_of(group: &'static NavGroup, team_name: Signal<String>) -> Option<AnyView> {
    if let Some(team) = group.team {
        let label = view! {
            <p class="text-muted-foreground flex h-6 items-center gap-2 px-2 text-xs font-medium">
                <EntityTile name=team_name color=team.color />
                <span class="truncate">{move || team_name.get()}</span>
            </p>
        };
        return Some(label.into_any());
    }
    let text = group.label?;
    let label = view! {
        <p class="text-muted-foreground flex h-6 items-center px-2 text-xs font-medium">{text}</p>
    };
    Some(label.into_any())
}

fn nav_row_of(
    item: &'static NavItem,
    shown_page_id: Memo<PageId>,
    counts: Signal<PageCounts>,
    indicator: TravelGroup,
    on_navigate: Callback<PageId>,
) -> impl IntoView + use<> {
    let item_id = item.id;
    let is_active = Signal::derive(move || shown_page_id.get() == item_id);
    let count = Signal::derive(move || count_of(counts.get(), item_id));
    view! {
        <NavRow
            item=item
            is_active=is_active
            indicator=indicator
            count=count
            on_select=on_navigate
        />
    }
}

/// The pages of one mode, with the way back to the app in settings. A leaving list keeps the
/// highlight of its own last page while it slides out.
#[component]
fn ModeNav(
    mode: SidebarMode,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    team_name: Signal<String>,
    active_page_id: Signal<PageId>,
    counts: Signal<PageCounts>,
    on_navigate: Callback<PageId>,
    on_back_to_app: Callback<()>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let indicator = use_travel_group();
    let shown_page_id = Memo::new(move |previous: Option<&PageId>| {
        let page_id = active_page_id.get();
        let is_own_page = mode_of(page_id) == mode;
        if is_own_page {
            return page_id;
        }
        let Some(previous) = previous else {
            return page_id;
        };
        *previous
    });
    let back_to_app = move |_: MouseEvent| on_back_to_app.run(());
    let is_settings_mode = mode == SidebarMode::Settings;
    let back_button = is_settings_mode.then(|| {
        view! {
            <button type="button" on:click=back_to_app class=NAV_ROW>
                <ArrowLeftIcon />
                <span class="relative min-w-0 flex-1 truncate">"Back to app"</span>
            </button>
        }
    });
    let group_of = move |group: &'static NavGroup| {
        let rows = group
            .items
            .iter()
            .map(|item| nav_row_of(item, shown_page_id, counts, indicator, on_navigate));
        let rows = rows.collect_view();
        let label = group_label_of(group, team_name);
        view! {
            <div class="flex flex-col gap-0.5">
                {label}
                <ul class="flex flex-col gap-px">{rows}</ul>
            </div>
        }
    };
    let groups = groups_of(mode);
    let nav_groups = groups.iter().map(group_of);
    let nav_groups = nav_groups.collect_view();
    view! {
        <nav
            aria-label=nav_label_of(mode)
            class="flex flex-col gap-4"
            style=move || presence.style()
            node_ref=presence.node()
        >
            {back_button}
            {nav_groups}
        </nav>
    }
    .into_any()
}

/// The sidebar: the workspace, search and quick create, the pages of the app or of its settings,
/// and the account. Switching modes slides one list out and the other in.
#[component]
pub fn AppSidebar(
    #[prop(into)] mode: Signal<SidebarMode>,
    workspaces: &'static [Workspace],
    #[prop(into)] workspace: Signal<&'static Workspace>,
    on_workspace_change: Callback<&'static str>,
    #[prop(into)] team_name: Signal<String>,
    #[prop(into)] active_page_id: Signal<PageId>,
    #[prop(into)] counts: Signal<PageCounts>,
    #[prop(into)] person_name: Signal<String>,
    #[prop(into)] person_role: Signal<String>,
    on_navigate: Callback<PageId>,
    on_back_to_app: Callback<()>,
    on_open_search: Callback<()>,
    on_create: Callback<CreateKind>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || mode_motion_of(should_reduce_motion.get(), mode.get()));
    let views = use_swap(mode, mode_key_of);
    let open_workspace_settings =
        Callback::new(move |()| on_navigate.run(PageId::SettingsTeamGeneral));
    view! {
        <div class="flex h-full min-h-0 flex-col gap-3">
            <div class="flex flex-col gap-2">
                <WorkspaceSwitcher
                    workspaces=workspaces
                    current=workspace
                    on_select=on_workspace_change
                    on_open_settings=open_workspace_settings
                />
                <div class="flex items-center gap-2">
                    <SearchTrigger on_open=on_open_search />
                    <QuickCreateMenu on_create=on_create />
                </div>
            </div>
            <div class="-mx-2 flex min-h-0 flex-1 flex-col overflow-x-hidden overflow-y-auto px-2">
                <For each=move || views.rows() key=|row| row.key let:row>
                    <ModeNav
                        mode=row.item
                        presence=row.presence
                        motion=motion
                        team_name=team_name
                        active_page_id=active_page_id
                        counts=counts
                        on_navigate=on_navigate
                        on_back_to_app=on_back_to_app
                    />
                </For>
            </div>
            <AccountMenu name=person_name role=person_role on_open_settings=on_navigate />
        </div>
    }
}

use gpui::{Empty, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ArrowLeftIcon;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
    use_travel_group,
};
use ndekoui_gpui::prelude::*;

use super::account_menu::AccountMenu;
use super::data::{NAV_GROUPS, NavGroup, PageId, SETTINGS_GROUPS, Workspace};
use super::quick_create_menu::{CreateKind, QuickCreateMenu};
use super::search_palette::SearchTrigger;
use super::sidebar_parts::{EntityTile, NavRow, nav_row_look};
use super::workspace_switcher::WorkspaceSwitcher;

#[derive(Clone, Copy, PartialEq)]
pub struct PageCounts {
    pub inbox: usize,
    pub my_tasks: usize,
    pub team_tasks: usize,
}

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

fn mode_key_of(mode: &SidebarMode) -> &'static str {
    nav_label_of(*mode)
}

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

struct GroupLabel {
    key: Key,
    group: &'static NavGroup,
    team_name: String,
}

component!(GroupLabel);

impl GroupLabel {
    #[track_caller]
    pub fn new(group: &'static NavGroup) -> Self {
        Self {
            key: Key::here(),
            group,
            team_name: String::new(),
        }
    }

    pub fn team_name(mut self, team_name: impl Into<String>) -> Self {
        self.team_name = team_name.into();
        self
    }
}

impl RenderOnce for GroupLabel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            group, team_name, ..
        } = self;

        if let Some(team) = group.team {
            let seed = team_name.clone();
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .flex()
                        .h_6()
                        .items_center()
                        .gap_2()
                        .px_2()
                        .text_xs()
                        .line_height(rems(1.0))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(EntityTile::new().name(seed).color(team.color))
                .child(div().look(Look::new().truncate()).child(team_name))
                .into_any_element();
        }
        let Some(label) = group.label else {
            return Empty.into_any_element();
        };
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .h_6()
                    .items_center()
                    .px_2()
                    .text_xs()
                    .line_height(rems(1.0))
                    .font_weight(FontWeight::MEDIUM),
            )
            .child(label)
            .into_any_element()
    }
}

struct ModeNav {
    key: Key,
    mode: SidebarMode,
    presence: PresenceRow,
    motion: PresenceMotion,
    team_name: String,
    active_page_id: PageId,
    counts: PageCounts,
    on_navigate: EventHandler<PageId>,
    on_back_to_app: EventHandler<()>,
}

component!(ModeNav);

impl ModeNav {
    #[track_caller]
    pub fn new(
        mode: SidebarMode,
        presence: PresenceRow,
        motion: PresenceMotion,
        active_page_id: PageId,
        counts: PageCounts,
    ) -> Self {
        Self {
            key: Key::here(),
            mode,
            presence,
            motion,
            team_name: String::new(),
            active_page_id,
            counts,
            on_navigate: Callback::new(|_| {}),
            on_back_to_app: Callback::new(|_| {}),
        }
    }

    pub fn team_name(mut self, team_name: impl Into<String>) -> Self {
        self.team_name = team_name.into();
        self
    }

    pub fn on_navigate(mut self, on_navigate: impl Fn(PageId) + 'static) -> Self {
        self.on_navigate = Callback::new(on_navigate);
        self
    }

    pub fn on_back_to_app(mut self, on_back_to_app: impl Fn(()) + 'static) -> Self {
        self.on_back_to_app = Callback::new(on_back_to_app);
        self
    }
}

impl RenderOnce for ModeNav {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            mode,
            presence,
            motion,
            team_name,
            active_page_id,
            counts,
            on_navigate,
            on_back_to_app,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let indicator = use_travel_group(window, cx);
        let last_page_id = use_hook(window, cx, || CopyValue::new(active_page_id));
        let is_own_page = mode_of(active_page_id) == mode;
        if is_own_page {
            last_page_id.set(active_page_id);
        }
        let shown_page_id = last_page_id.cloned();
        let is_settings_mode = mode == SidebarMode::Settings;
        let groups = groups_of(mode);
        div()
            .look(cn([Look::new().flex().flex_col().gap_4(), presence.look()]))
            .role(Role::Navigation)
            .aria_label(nav_label_of(mode))
            .when(is_settings_mode, |parent| {
                parent.child(
                    html::button()
                        .look(nav_row_look())
                        .on_click(move |_| on_back_to_app.call(()))
                        .child(ArrowLeftIcon::new())
                        .child(
                            div()
                                .look(Look::new().relative().min_w_0().flex_1().truncate())
                                .child("Back to app"),
                        ),
                )
            })
            .children(groups.iter().map(|group| {
                div()
                    .id(group.id)
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(GroupLabel::new(group).team_name(team_name.clone()))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_px())
                            .role(Role::List)
                            .children(group.items.iter().map(|item| {
                                NavRow::new(item, indicator)
                                    .key(item.label)
                                    .is_active(item.id == shown_page_id)
                                    .count(count_of(counts, item.id))
                                    .on_select({
                                        let on_navigate = on_navigate.clone();
                                        move |event| on_navigate.call(event)
                                    })
                            })),
                    )
            }))
            .carried(presence)
    }
}

pub struct AppSidebar {
    key: Key,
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
}

component!(AppSidebar);

#[allow(dead_code)]
impl AppSidebar {
    #[track_caller]
    pub fn new(
        mode: SidebarMode,
        workspaces: &'static [Workspace],
        workspace: &'static Workspace,
        active_page_id: PageId,
        counts: PageCounts,
    ) -> Self {
        Self {
            key: Key::here(),
            mode,
            workspaces,
            workspace,
            on_workspace_change: Callback::new(|_| {}),
            team_name: String::new(),
            active_page_id,
            counts,
            person_name: String::new(),
            person_role: String::new(),
            on_navigate: Callback::new(|_| {}),
            on_back_to_app: Callback::new(|_| {}),
            on_open_search: Callback::new(|_| {}),
            on_create: Callback::new(|_| {}),
        }
    }

    pub fn on_workspace_change(
        mut self,
        on_workspace_change: impl Fn(&'static str) + 'static,
    ) -> Self {
        self.on_workspace_change = Callback::new(on_workspace_change);
        self
    }

    pub fn team_name(mut self, team_name: impl Into<String>) -> Self {
        self.team_name = team_name.into();
        self
    }

    pub fn person_name(mut self, person_name: impl Into<String>) -> Self {
        self.person_name = person_name.into();
        self
    }

    pub fn person_role(mut self, person_role: impl Into<String>) -> Self {
        self.person_role = person_role.into();
        self
    }

    pub fn on_navigate(mut self, on_navigate: impl Fn(PageId) + 'static) -> Self {
        self.on_navigate = Callback::new(on_navigate);
        self
    }

    pub fn on_back_to_app(mut self, on_back_to_app: impl Fn(()) + 'static) -> Self {
        self.on_back_to_app = Callback::new(on_back_to_app);
        self
    }

    pub fn on_open_search(mut self, on_open_search: impl Fn(()) + 'static) -> Self {
        self.on_open_search = Callback::new(on_open_search);
        self
    }

    pub fn on_create(mut self, on_create: impl Fn(CreateKind) + 'static) -> Self {
        self.on_create = Callback::new(on_create);
        self
    }
}

impl RenderOnce for AppSidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            mode,
            workspaces,
            workspace,
            on_workspace_change,
            team_name,
            active_page_id,
            counts,
            person_name,
            person_role,
            on_navigate,
            on_back_to_app,
            on_open_search,
            on_create,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = mode_motion_of(should_reduce_motion(), mode);
        let views = use_swap(window, cx, &mode, mode_key_of);
        let rows = views.rows();
        div()
            .look(Look::new().flex().h_full().min_h_0().flex_col().gap_3())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        WorkspaceSwitcher::new(workspaces, workspace)
                            .on_select(move |event| on_workspace_change.call(event))
                            .on_open_settings({
                                let on_navigate = on_navigate.clone();
                                move |()| on_navigate.call(PageId::SettingsTeamGeneral)
                            }),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                SearchTrigger::new()
                                    .on_open(move |event| on_open_search.call(event)),
                            )
                            .child(
                                QuickCreateMenu::new()
                                    .on_create(move |event| on_create.call(event)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_neg_2()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .overflow_x_hidden()
                            .overflow_y_scroll()
                            .px_2(),
                    )
                    .children(rows.into_iter().map(|row| {
                        ModeNav::new(row.item, row.presence, motion, active_page_id, counts)
                            .key(row.key)
                            .team_name(team_name.clone())
                            .on_navigate({
                                let on_navigate = on_navigate.clone();
                                move |event| on_navigate.call(event)
                            })
                            .on_back_to_app({
                                let on_back_to_app = on_back_to_app.clone();
                                move |event| on_back_to_app.call(event)
                            })
                    })),
            )
            .child(
                AccountMenu::new()
                    .name(person_name)
                    .role(person_role)
                    .on_open_settings(move |event| on_navigate.call(event)),
            )
    }
}

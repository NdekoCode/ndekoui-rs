use gpui::{Empty, Role};
use ndekoui_gpui::icons::LayoutIcon;
use ndekoui_gpui::motion::use_travel_group;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::account_menu::AccountMenu;
use super::data::{NavGroup, PageId, Person, Workspace};
use super::quick_create_menu::{CreateKind, QuickCreateMenu};
use super::search_palette::SearchTrigger;
use super::sidebar_parts::{EntityTile, NavRow};
use super::workspace_switcher::WorkspaceSwitcher;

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

struct GroupLabel {
    key: Key,
    group: &'static NavGroup,
}

component!(GroupLabel);

impl GroupLabel {
    #[track_caller]
    pub fn new(group: &'static NavGroup) -> Self {
        Self {
            key: Key::here(),
            group,
        }
    }
}

impl RenderOnce for GroupLabel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { group, .. } = self;

        if let Some(team) = group.team {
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
                .child(EntityTile::new(team))
                .child(team.name)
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

pub struct AppSidebar {
    key: Key,
    workspaces: &'static [Workspace],
    workspace: &'static Workspace,
    on_workspace_change: EventHandler<&'static str>,
    groups: &'static [NavGroup],
    active_page_id: PageId,
    counts: PageCounts,
    person: &'static Person,
    on_navigate: EventHandler<PageId>,
    on_open_search: EventHandler<()>,
    on_create: EventHandler<CreateKind>,
    on_hide: Option<EventHandler<()>>,
}

component!(AppSidebar);

#[allow(dead_code)]
impl AppSidebar {
    #[track_caller]
    pub fn new(
        workspaces: &'static [Workspace],
        workspace: &'static Workspace,
        groups: &'static [NavGroup],
        active_page_id: PageId,
        counts: PageCounts,
        person: &'static Person,
    ) -> Self {
        Self {
            key: Key::here(),
            workspaces,
            workspace,
            on_workspace_change: Callback::new(|_| {}),
            groups,
            active_page_id,
            counts,
            person,
            on_navigate: Callback::new(|_| {}),
            on_open_search: Callback::new(|_| {}),
            on_create: Callback::new(|_| {}),
            on_hide: None,
        }
    }

    pub fn on_workspace_change(
        mut self,
        on_workspace_change: impl Fn(&'static str) + 'static,
    ) -> Self {
        self.on_workspace_change = Callback::new(on_workspace_change);
        self
    }

    pub fn on_navigate(mut self, on_navigate: impl Fn(PageId) + 'static) -> Self {
        self.on_navigate = Callback::new(on_navigate);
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

    pub fn on_hide(mut self, on_hide: impl Fn(()) + 'static) -> Self {
        self.on_hide = Some(Callback::new(on_hide));
        self
    }
}

impl RenderOnce for AppSidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            workspaces,
            workspace,
            on_workspace_change,
            groups,
            active_page_id,
            counts,
            person,
            on_navigate,
            on_open_search,
            on_create,
            on_hide,
            ..
        } = self;

        let indicator = use_travel_group(window, cx);
        div()
            .look(Look::new().flex().h_full().min_h_0().flex_col().gap_3())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1())
                            .child(
                                WorkspaceSwitcher::new(workspaces, workspace)
                                    .on_select(move |event| on_workspace_change.call(event)),
                            )
                            .when_some(on_hide, |parent, on_hide| {
                                parent.child(
                                    Button::new()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::IconSm)
                                        .aria_label("Hide sidebar")
                                        .on_click(move |_| on_hide.call(()))
                                        .child(LayoutIcon::new()),
                                )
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
                            .gap_4()
                            .overflow_y_scroll()
                            .px_2(),
                    )
                    .role(Role::Navigation)
                    .aria_label("Main")
                    .children(groups.iter().map(|group| {
                        div()
                            .id(group.id)
                            .look(Look::new().flex().flex_col().gap_0p5())
                            .child(GroupLabel::new(group))
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_px())
                                    .role(Role::List)
                                    .children(group.items.iter().map(|item| {
                                        NavRow::new(item, indicator)
                                            .key(item.label)
                                            .is_active(item.id == active_page_id)
                                            .count(count_of(counts, item.id))
                                            .on_select({
                                                let on_navigate = on_navigate.clone();
                                                move |event| on_navigate.call(event)
                                            })
                                    })),
                            )
                    })),
            )
            .child(AccountMenu::new(person))
    }
}

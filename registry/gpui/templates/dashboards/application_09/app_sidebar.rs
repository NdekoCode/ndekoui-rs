use gpui::Role;
use ndekoui_gpui::motion::use_travel_group;
use ndekoui_gpui::prelude::*;

use super::account_menu::AccountMenu;
use super::data::{NavGroup, PageId, Person, Workspace};
use super::sidebar_parts::NavRow;
use super::workspace_switcher::WorkspaceSwitcher;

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

pub struct AppSidebar {
    key: Key,
    workspaces: &'static [Workspace],
    workspace: &'static Workspace,
    groups: &'static [NavGroup],
    active_page_id: PageId,
    counts: PageCounts,
    person: &'static Person,
    look: Look,
    on_workspace_change: EventHandler<&'static str>,
    on_navigate: EventHandler<PageId>,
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
            groups,
            active_page_id,
            counts,
            person,
            look: Look::new(),
            on_workspace_change: Callback::new(|_| {}),
            on_navigate: Callback::new(|_| {}),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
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
}

impl RenderOnce for AppSidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            workspaces,
            workspace,
            groups,
            active_page_id,
            counts,
            person,
            look,
            on_workspace_change,
            on_navigate,
            ..
        } = self;

        let indicator = use_travel_group(window, cx);
        let looks = cn([Look::new().flex().min_h_0().flex_col().gap_3(), look]);
        div()
            .look(looks)
            .child(
                WorkspaceSwitcher::new(workspaces, workspace)
                    .on_select(move |event| on_workspace_change.call(event)),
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
                            .when_some(group.label, |parent, label| {
                                parent.child(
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
                                        .child(label),
                                )
                            })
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

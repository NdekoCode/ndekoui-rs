use gpui::{Empty, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ArrowLeftIcon;
use ndekoui_gpui::motion::use_travel_group;
use ndekoui_gpui::prelude::*;

use super::account_menu::AccountMenu;
use super::data::{NavGroup, PageId, Person, Workspace};
use super::search_palette::SearchTrigger;
use super::sidebar_parts::{NavRow, nav_row_look};
use super::workspace_switcher::WorkspaceSwitcher;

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
    workspace: Workspace,
    groups: &'static [NavGroup],
    active_page_id: PageId,
    person: &'static Person,
    name: String,
    role: String,
    photo: String,
    on_navigate: EventHandler<PageId>,
    on_open_search: EventHandler<()>,
}

component!(AppSidebar);

#[allow(dead_code)]
impl AppSidebar {
    #[track_caller]
    pub fn new(
        workspace: Workspace,
        groups: &'static [NavGroup],
        active_page_id: PageId,
        person: &'static Person,
    ) -> Self {
        Self {
            key: Key::here(),
            workspace,
            groups,
            active_page_id,
            person,
            name: String::new(),
            role: String::new(),
            photo: String::new(),
            on_navigate: Callback::new(|_| {}),
            on_open_search: Callback::new(|_| {}),
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn role(mut self, role: impl Into<String>) -> Self {
        self.role = role.into();
        self
    }

    pub fn photo(mut self, photo: impl Into<String>) -> Self {
        self.photo = photo.into();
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
}

impl RenderOnce for AppSidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            workspace,
            groups,
            active_page_id,
            person,
            name,
            role,
            photo,
            on_navigate,
            on_open_search,
            ..
        } = self;

        let indicator = use_travel_group(window, cx);
        div()
            .look(Look::new().flex().h_full().min_h_0().flex_col().gap_3())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(WorkspaceSwitcher::new(workspace).on_open_settings({
                        let on_navigate = on_navigate.clone();
                        move |_| on_navigate.call(PageId::Workspace)
                    }))
                    .child(div().look(Look::new().flex().items_center()).child(
                        SearchTrigger::new().on_open(move |event| on_open_search.call(event)),
                    )),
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
                    .aria_label("Settings")
                    .child(
                        html::anchor()
                            .look(nav_row_look())
                            .href("#")
                            .child(ArrowLeftIcon::new())
                            .child(
                                div()
                                    .look(Look::new().relative().min_w_0().flex_1().truncate())
                                    .child("Back to app"),
                            ),
                    )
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
                                            .on_select({
                                                let on_navigate = on_navigate.clone();
                                                move |event| on_navigate.call(event)
                                            })
                                    })),
                            )
                    })),
            )
            .child(
                AccountMenu::new(person)
                    .name(name)
                    .role(role)
                    .photo(photo)
                    .on_open_settings(move |event| on_navigate.call(event)),
            )
    }
}

use ndekoui_gpui::icons::MenuIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::NavItem;
use super::notification_menu::NotificationMenu;
use super::search_palette::SearchTrigger;
use super::session::NotificationEntry;

fn page_icon_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_4()
        .flex_shrink_0()
}

fn page_icon_of(page: &NavItem) -> AnyElement {
    (page.icon).draw().look(page_icon_look()).into_any_element()
}

pub struct TopBar {
    key: Key,
    workspace_name: &'static str,
    page: &'static NavItem,
    notifications: Vec<NotificationEntry>,
    on_open_navigation: EventHandler<()>,
    on_open_search: EventHandler<()>,
    on_read_notifications: EventHandler<()>,
}

component!(TopBar);

#[allow(dead_code)]
impl TopBar {
    #[track_caller]
    pub fn new(page: &'static NavItem, notifications: Vec<NotificationEntry>) -> Self {
        Self {
            key: Key::here(),
            workspace_name: "",
            page,
            notifications,
            on_open_navigation: Callback::new(|_| {}),
            on_open_search: Callback::new(|_| {}),
            on_read_notifications: Callback::new(|_| {}),
        }
    }

    pub fn workspace_name(mut self, workspace_name: &'static str) -> Self {
        self.workspace_name = workspace_name;
        self
    }

    pub fn on_open_navigation(mut self, on_open_navigation: impl Fn(()) + 'static) -> Self {
        self.on_open_navigation = Callback::new(on_open_navigation);
        self
    }

    pub fn on_open_search(mut self, on_open_search: impl Fn(()) + 'static) -> Self {
        self.on_open_search = Callback::new(on_open_search);
        self
    }

    pub fn on_read_notifications(mut self, on_read_notifications: impl Fn(()) + 'static) -> Self {
        self.on_read_notifications = Callback::new(on_read_notifications);
        self
    }
}

impl RenderOnce for TopBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            workspace_name,
            page,
            notifications,
            on_open_navigation,
            on_open_search,
            on_read_notifications,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .hairline_b()
                    .border_color(theme().border)
                    .flex()
                    .h_11()
                    .flex_shrink_0()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .at_container_named("app", px(672.0), |look| look.px_4()),
            )
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .at_container_named("app", px(768.0), |look| look.hidden()),
                    )
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Open navigation")
                    .data("nav-open", true)
                    .on_click(move |_| on_open_navigation.call(()))
                    .child(MenuIcon::new()),
            )
            .child(
                Breadcrumb::new().look(Look::new().min_w_0()).child(
                    BreadcrumbList::new()
                        .look(Look::new().flex_nowrap())
                        .child(
                            div()
                                .look(Look::new().flex())
                                .data("aria-hidden", true)
                                .child(page_icon_of(page)),
                        )
                        .child(
                            BreadcrumbItem::new()
                                .look(Look::new().hidden().at_container_named(
                                    "app",
                                    px(576.0),
                                    |look| look.flex(),
                                ))
                                .child(workspace_name),
                        )
                        .child(
                            BreadcrumbSeparator::new().look(
                                Look::new()
                                    .hidden()
                                    .at_container_named("app", px(576.0), |look| look.block()),
                            ),
                        )
                        .child(
                            BreadcrumbItem::new().look(Look::new().min_w_0()).child(
                                BreadcrumbPage::new()
                                    .look(Look::new().truncate())
                                    .child(page.label),
                            ),
                        ),
                ),
            )
            .child(
                div()
                    .look(Look::new().ml_auto().flex().items_center().gap_1p5())
                    .children(
                        SearchTrigger::new()
                            .on_open(move |event| on_open_search.call(event))
                            .roots(window, cx),
                    )
                    .child(
                        NotificationMenu::new(notifications)
                            .on_read_all(move |event| on_read_notifications.call(event)),
                    ),
            )
    }
}

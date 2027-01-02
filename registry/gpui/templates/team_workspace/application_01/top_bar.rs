use gpui::Role;
use ndekoui_gpui::icons::{LayoutIcon, MenuIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{NavItem, Person};
use super::task_glyphs::PersonAvatar;

const STACK_LIMIT: usize = 4;

fn stacked_avatar_look() -> Look {
    Look::new()
        .ring(px(2.0), theme().background)
        .ml_neg_1p5()
        .size_6()
        .text_size(px(10.0))
        .first(|look| look.ml_0())
}

fn hidden_count_look() -> Look {
    Look::new()
        .bg(theme().muted)
        .text_color(theme().muted_foreground)
        .ring(px(2.0), theme().background)
        .ml_neg_1p5()
        .flex()
        .size_6()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_size(px(10.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn page_icon_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_4()
        .flex_shrink_0()
}

fn page_icon_of(page: &NavItem) -> AnyElement {
    (page.icon).draw().look(page_icon_look()).into_any_element()
}

struct AvatarStack {
    key: Key,
    people: &'static [Person],
}

component!(AvatarStack);

impl AvatarStack {
    #[track_caller]
    pub fn new(people: &'static [Person]) -> Self {
        Self {
            key: Key::here(),
            people,
        }
    }
}

impl RenderOnce for AvatarStack {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { people, .. } = self;

        let shown_count = people.len().min(STACK_LIMIT);
        let shown = &people[..shown_count];
        let hidden_count = people.len() - shown.len();
        let has_hidden = hidden_count > 0;
        div()
            .look(Look::new().hidden().items_center().sm(|look| look.flex()))
            .role(Role::Group)
            .aria_label("Team members")
            .children(shown.iter().map(|person| {
                PersonAvatar::new(*person)
                    .key(person.id)
                    .look(stacked_avatar_look())
            }))
            .when(has_hidden, |parent| {
                parent.child(
                    div()
                        .look(hidden_count_look())
                        .child(format!("+{hidden_count}")),
                )
            })
    }
}

pub struct TopBar {
    key: Key,
    page: &'static NavItem,
    ancestor: Option<&'static str>,
    people: &'static [Person],
    is_sidebar_hidden: bool,
    on_show_sidebar: EventHandler<()>,
    on_open_navigation: EventHandler<()>,
    children: Vec<AnyElement>,
}

component!(TopBar);

#[allow(dead_code)]
impl TopBar {
    #[track_caller]
    pub fn new(page: &'static NavItem, people: &'static [Person]) -> Self {
        Self {
            key: Key::here(),
            page,
            ancestor: None,
            people,
            is_sidebar_hidden: false,
            on_show_sidebar: Callback::new(|_| {}),
            on_open_navigation: Callback::new(|_| {}),
            children: Vec::new(),
        }
    }

    pub fn ancestor(mut self, ancestor: &'static str) -> Self {
        self.ancestor = Some(ancestor);
        self
    }

    pub fn is_sidebar_hidden(mut self, is_sidebar_hidden: bool) -> Self {
        self.is_sidebar_hidden = is_sidebar_hidden;
        self
    }

    pub fn on_show_sidebar(mut self, on_show_sidebar: impl Fn(()) + 'static) -> Self {
        self.on_show_sidebar = Callback::new(on_show_sidebar);
        self
    }

    pub fn on_open_navigation(mut self, on_open_navigation: impl Fn(()) + 'static) -> Self {
        self.on_open_navigation = Callback::new(on_open_navigation);
        self
    }
}

impl ParentElement for TopBar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TopBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            page,
            ancestor,
            people,
            is_sidebar_hidden,
            on_show_sidebar,
            on_open_navigation,
            children,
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
                    .md(|look| look.px_4()),
            )
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .md(|look| look.hidden()),
                    )
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Open navigation")
                    .on_click(move |_| on_open_navigation.call(()))
                    .child(MenuIcon::new()),
            )
            .when(is_sidebar_hidden, |parent| {
                parent.child(
                    Button::new()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .hidden()
                                .md(|look| look.flex()),
                        )
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconSm)
                        .aria_label("Show sidebar")
                        .on_click(move |_| on_show_sidebar.call(()))
                        .child(LayoutIcon::new()),
                )
            })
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
                        .when_some(ancestor, |parent, name| {
                            parent
                                .child(
                                    BreadcrumbItem::new()
                                        .look(Look::new().hidden().sm(|look| look.flex()))
                                        .child(name),
                                )
                                .child(
                                    BreadcrumbSeparator::new()
                                        .look(Look::new().hidden().sm(|look| look.block())),
                                )
                        })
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
                    .look(Look::new().ml_auto().flex().items_center().gap_2())
                    .child(AvatarStack::new(people))
                    .children(children),
            )
    }
}

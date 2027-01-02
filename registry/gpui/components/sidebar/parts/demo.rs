use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{BoxIcon, Icon};
use ndekoui_gpui::prelude::*;

use crate::components::sidebar::parts::pages::{Page, Record};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::sidebar::{
    SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem, SidebarTrigger,
};

fn frame_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .h(rems(36.0))
        .w_full()
        .min_w_0()
        .max_w(rems(56.0))
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn bar_look() -> Look {
    Look::new()
        .flex()
        .h_12()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .px_3()
}

fn body_look() -> Look {
    Look::new()
        .flex()
        .min_h_0()
        .flex_1()
        .flex_col()
        .gap_3()
        .overflow_y_scroll()
        .px_4()
        .pb_4()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .motion_reduce(|look| look.no_transition())
        .starting(|look| look.opacity(0.0))
}

fn record_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2p5()
}

fn brand_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .min_w_0()
        .items_center()
        .gap_2()
        .overflow_hidden()
        .px_1()
        .whitespace_nowrap()
}

fn brand_tile_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
}

pub fn glyph(icon: Icon) -> AnyElement {
    icon.draw().into_any_element()
}

pub struct DemoFrame {
    key: Key,
    children: Vec<AnyElement>,
}

component!(DemoFrame);
ndekoui_gpui::default_new!(DemoFrame);

#[allow(dead_code)]
impl DemoFrame {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for DemoFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DemoFrame {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { children, .. } = self;

        div().look(frame_look()).children(children)
    }
}

pub struct PageBar {
    key: Key,
    title: String,
    children: Vec<AnyElement>,
}

component!(PageBar);
ndekoui_gpui::default_new!(PageBar);

#[allow(dead_code)]
impl PageBar {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }
}

impl ParentElement for PageBar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PageBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title, children, ..
        } = self;

        div()
            .look(bar_look())
            .child(SidebarTrigger::new())
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(title),
            )
            .children(children)
    }
}

pub struct RecordList {
    key: Key,
    records: &'static [Record],
}

component!(RecordList);

#[allow(dead_code)]
impl RecordList {
    #[track_caller]
    pub fn new(records: &'static [Record]) -> Self {
        Self {
            key: Key::here(),
            records,
        }
    }
}

impl RenderOnce for RecordList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { records, .. } = self;

        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .role(Role::List)
            .children(records.iter().map(|record| {
                div()
                    .id(record.title)
                    .look(record_look())
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(record.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(record.hint),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(record.meta),
                    )
            }))
    }
}

struct PageBody {
    key: Key,
    page: &'static Page,
}

component!(PageBody);

impl PageBody {
    #[track_caller]
    pub fn new(page: &'static Page) -> Self {
        Self {
            key: Key::here(),
            page,
        }
    }
}

impl RenderOnce for PageBody {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { page, .. } = self;

        div()
            .look(body_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(px(13.0)),
                    )
                    .child(page.summary),
            )
            .child(RecordList::new(page.records))
    }
}

pub struct PageView {
    key: Key,
    page: &'static Page,
    children: Vec<AnyElement>,
}

roots!(PageView);

#[allow(dead_code)]
impl PageView {
    #[track_caller]
    pub fn new(page: &'static Page) -> Self {
        Self {
            key: Key::here(),
            page,
            children: Vec::new(),
        }
    }
}

impl ParentElement for PageView {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderRoots for PageView {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { page, children, .. } = self;

        Roots::new()
            .child(PageBar::new().title(page.label).children(children))
            .children(std::iter::once(page).map(|shown| PageBody::new(shown).key(shown.id)))
    }
}

pub struct PageButton {
    key: Key,
    page: &'static Page,
    active: Signal<String>,
    count: u32,
}

component!(PageButton);

#[allow(dead_code)]
impl PageButton {
    #[track_caller]
    pub fn new(page: &'static Page, active: Signal<String>) -> Self {
        Self {
            key: Key::here(),
            page,
            active,
            count: 0,
        }
    }

    pub fn count(mut self, count: u32) -> Self {
        self.count = count;
        self
    }
}

impl RenderOnce for PageButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            page,
            active,
            count,
            ..
        } = self;

        let active = active;
        let is_active = active() == page.id;
        let has_count = count > 0;
        SidebarMenuItem::new()
            .child(
                SidebarMenuButton::new()
                    .is_active(is_active)
                    .tooltip(page.label)
                    .on_click({
                        let page = page;
                        move |_| active.set(page.id.to_string())
                    })
                    .child(glyph(page.icon))
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child(page.label),
                    ),
            )
            .when(has_count, |parent| {
                parent.child(SidebarMenuBadge::new().child(count.to_string()))
            })
    }
}

pub struct BrandRow {
    key: Key,
    name: String,
}

component!(BrandRow);
ndekoui_gpui::default_new!(BrandRow);

#[allow(dead_code)]
impl BrandRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: String::new(),
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }
}

impl RenderOnce for BrandRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { name, .. } = self;

        div()
            .look(brand_look())
            .child(
                div()
                    .look(brand_tile_look())
                    .child(BoxIcon::new().look(Look::new().size_3p5())),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::SEMIBOLD)
                            .transition(Moves::OPACITY, 150, Curve::Default)
                            .group_data("sidebar", "collapsed=icon", |look| look.opacity(0.0)),
                    )
                    .child(name),
            )
    }
}

pub struct PersonFace {
    key: Key,
    name: String,
    hint: String,
}

roots!(PersonFace);

#[allow(dead_code)]
impl PersonFace {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: String::new(),
            hint: String::new(),
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }
}

impl RenderRoots for PersonFace {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { name, hint, .. } = self;

        Roots::new()
            .child(Avatar::new().look(Look::new().size_6()).seed(name.clone()))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::NORMAL),
                            )
                            .child(hint),
                    ),
            )
    }
}

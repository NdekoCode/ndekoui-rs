use gpui::{Empty, Role};
use ndekoui_gpui::icons::SearchIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::input::Input;

fn row_look() -> Look {
    Look::new()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_4()
        .gap_y_3()
        .py_4()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.starting(|look| look.translate_y(px(0.0))))
        .starting(|look| look.translate_y(rems(0.375)).opacity(0.0))
}

pub struct Panel {
    key: Key,
    children: Vec<AnyElement>,
}

component!(Panel);
ndekoui_gpui::default_new!(Panel);

#[allow(dead_code)]
impl Panel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for Panel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Panel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { children, .. } = self;

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .rounded(theme().radius_xl)
                    .p_5(),
            )
            .children(children)
    }
}

pub struct RowPanel {
    key: Key,
    label: &'static str,
    children: Vec<AnyElement>,
}

component!(RowPanel);
ndekoui_gpui::default_new!(RowPanel);

#[allow(dead_code)]
impl RowPanel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl ParentElement for RowPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for RowPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label, children, ..
        } = self;

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .children_look(|look| {
                        look.not_last(|look| {
                            look.border_b(theme().hairline).border_color(theme().border)
                        })
                    })
                    .rounded(theme().radius_xl)
                    .px_5(),
            )
            .role(Role::List)
            .aria_label(label)
            .children(children)
    }
}

pub struct PanelRow {
    key: Key,
    lead: AnyElement,
    title: String,
    line: String,
    badge: Option<AnyElement>,
    children: Vec<AnyElement>,
}

component!(PanelRow);
ndekoui_gpui::default_new!(PanelRow);

#[allow(dead_code)]
impl PanelRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            lead: Empty.into_any_element(),
            title: String::new(),
            line: String::new(),
            badge: None,
            children: Vec::new(),
        }
    }

    pub fn lead(mut self, lead: impl IntoElement) -> Self {
        self.lead = lead.into_any_element();
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.line = line.into();
        self
    }

    pub fn badge(mut self, badge: impl IntoElement) -> Self {
        self.badge = Some(badge.into_any_element());
        self
    }
}

impl ParentElement for PanelRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PanelRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            lead,
            title,
            line,
            badge,
            children,
            ..
        } = self;

        div()
            .look(row_look())
            .child(lead)
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1().flex_basis(rems(12.0)))
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(title),
                            )
                            .children(badge),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(line),
                    ),
            )
            .children(children)
    }
}

pub struct RowMark {
    key: Key,
    children: Vec<AnyElement>,
}

component!(RowMark);
ndekoui_gpui::default_new!(RowMark);

#[allow(dead_code)]
impl RowMark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for RowMark {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for RowMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { children, .. } = self;

        div()
            .look(
                Look::new()
                    .keycap_3d()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .size_9()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(theme().radius_lg),
            )
            .data("aria-hidden", true)
            .children(children)
    }
}

pub struct SearchBox {
    key: Key,
    label: &'static str,
    value: Signal<String>,
}

component!(SearchBox);

#[allow(dead_code)]
impl SearchBox {
    #[track_caller]
    pub fn new(value: Signal<String>) -> Self {
        Self {
            key: Key::here(),
            label: "",
            value,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for SearchBox {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { label, value, .. } = self;

        div()
            .look(
                Look::new()
                    .relative()
                    .min_w_0()
                    .flex_1()
                    .flex_basis(rems(12.0)),
            )
            .child(
                SearchIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .pointer_events_none()
                        .absolute()
                        .left_2p5()
                        .top_1_2()
                        .size_4()
                        .translate_y(relative(-0.5)),
                ),
            )
            .child(
                Input::new()
                    .look(Look::new().pl_8())
                    .r#type("search")
                    .aria_label(label)
                    .placeholder(label)
                    .value(value())
                    .on_value_change(move |next: String| value.set(next)),
            )
    }
}

#![allow(dead_code, reason = "a screen uses only some of the parts")]

use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};

pub const SIMULATED: &str = "Simulated prices";

pub const ILLUSTRATIVE: &str = "Illustrative";

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .container()
        .flex()
        .w_full()
        .min_w_0()
        .flex_col()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn panel_header_look() -> Look {
    Look::new()
        .flex()
        .min_h_12()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x_3()
        .gap_y_2()
        .px_4()
        .py_2p5()
}

fn figure_row_look() -> Look {
    Look::new()
        .flex()
        .min_h_7()
        .items_center()
        .justify_between()
        .gap_3()
        .text_size(px(13.0))
}

pub struct Panel {
    key: Key,
    title: String,
    note: Option<String>,
    actions: Option<AnyElement>,
    look: Option<Look>,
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
            title: String::new(),
            note: None,
            actions: None,
            look: None,
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for Panel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Panel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            note,
            actions,
            look,
            children,
            ..
        } = self;

        let caller_looks = look.unwrap_or_default();
        let looks = cn([panel_look(), caller_looks]);
        div()
            .look(looks)
            .child(
                div()
                    .look(panel_header_look())
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(title),
                            )
                            .when_some(note, |parent, note| {
                                parent.child(
                                    Badge::new()
                                        .look(Look::new().flex_shrink_0())
                                        .variant(BadgeVariant::Secondary)
                                        .child(note),
                                )
                            }),
                    )
                    .children(actions),
            )
            .children(children)
    }
}

pub struct SymbolCell {
    key: Key,
    symbol: &'static str,
    name: &'static str,
}

component!(SymbolCell);
ndekoui_gpui::default_new!(SymbolCell);

#[allow(dead_code)]
impl SymbolCell {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            symbol: "",
            name: "",
        }
    }

    pub fn symbol(mut self, symbol: &'static str) -> Self {
        self.symbol = symbol;
        self
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }
}

impl RenderOnce for SymbolCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { symbol, name, .. } = self;

        div()
            .look(Look::new().flex().min_w_0().items_center().gap_2p5())
            .child(CompanyMark::new().seed(name).size(CompanyMarkSize::Lg))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().text_left())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(symbol),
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
                            .child(name),
                    ),
            )
    }
}

pub struct FigureRow {
    key: Key,
    label: String,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(FigureRow);
ndekoui_gpui::default_new!(FigureRow);

#[allow(dead_code)]
impl FigureRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            look: None,
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for FigureRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for FigureRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            look,
            children,
            ..
        } = self;

        let caller_looks = look.unwrap_or_default();
        let value_look = cn([
            Look::new()
                .text_right()
                .font_weight(FontWeight::MEDIUM)
                .tabular(),
            caller_looks,
        ]);
        div()
            .look(figure_row_look())
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child(label),
            )
            .child(div().look(value_look).children(children))
    }
}

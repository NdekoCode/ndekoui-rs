use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{ArrowDownLeftIcon, ArrowUpRightIcon, ExchangeIcon, Icon};
use ndekoui_gpui::prelude::*;

use super::choice_menu::Choice;
use super::data::{TOKENS, Token};
use super::model::{MoveKind, MoveRow, MoveState};

pub fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

pub fn token_choices() -> Vec<Choice> {
    let tokens = TOKENS.iter();
    let choices = tokens.map(|token| Choice::new(token.symbol, token.symbol));
    choices.collect()
}

fn icon_of(kind: MoveKind) -> Icon {
    match kind {
        MoveKind::Received => ArrowDownLeftIcon,
        MoveKind::Sent => ArrowUpRightIcon,
        MoveKind::Swapped => ExchangeIcon,
    }
}

fn line_look_of(state: MoveState) -> Look {
    match state {
        MoveState::Pending => Look::new()
            .text_color(theme().warning_foreground)
            .truncate()
            .text_xs()
            .line_height(rems(1.0)),
        MoveState::Done => Look::new()
            .text_color(theme().muted_foreground)
            .truncate()
            .text_xs()
            .line_height(rems(1.0)),
        MoveState::Failed => Look::new()
            .text_color(theme().destructive_ink)
            .truncate()
            .text_xs()
            .line_height(rems(1.0)),
    }
}

fn tint_of(token: &Token) -> Look {
    let series = token.series;
    let ground = format!("color-mix(in oklab, {series} 22%, var(--card))");
    let ink = format!("color-mix(in oklab, {series} 50%, var(--foreground))");
    Look::new()
        .bg(css_color(&ground))
        .text_color(css_color(&ink))
}

pub struct TokenMark {
    key: Key,
    token: &'static Token,
}

component!(TokenMark);

#[allow(dead_code)]
impl TokenMark {
    #[track_caller]
    pub fn new(token: &'static Token) -> Self {
        Self {
            key: Key::here(),
            token,
        }
    }
}

impl RenderOnce for TokenMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { token, .. } = self;

        let initial = &token.symbol[..1];
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .size_9()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .text_sm()
                    .line_height(rems(1.25))
                    .font_weight(FontWeight::SEMIBOLD),
                tint_of(token),
            ]))
            .data("aria-hidden", true)
            .child(initial.to_string())
    }
}

pub struct MoveItem {
    key: Key,
    row: MoveRow,
}

component!(MoveItem);

#[allow(dead_code)]
impl MoveItem {
    #[track_caller]
    pub fn new(row: MoveRow) -> Self {
        Self {
            key: Key::here(),
            row,
        }
    }
}

impl RenderOnce for MoveItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { row, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_3()
                    .py_2p5()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.06))
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_8()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .svg_look(|look| look.size_4()),
                    )
                    .data("aria-hidden", true)
                    .child(icon_of(row.kind).draw().into_any_element()),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                            .child(row.title.clone()),
                    )
                    .child(div().look(line_look_of(row.state)).child(row.line.clone())),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_shrink_0()
                            .flex_col()
                            .text_right()
                            .tabular(),
                    )
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child(row.amount.clone()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(row.worth.clone()),
                    ),
            )
    }
}

pub struct DetailRow {
    key: Key,
    label: &'static str,
    value: String,
}

component!(DetailRow);
ndekoui_gpui::default_new!(DetailRow);

#[allow(dead_code)]
impl DetailRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: String::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }
}

impl RenderOnce for DetailRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { label, value, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .items_baseline()
                    .justify_between()
                    .gap_4()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child(label),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .truncate()
                            .text_right()
                            .font_weight(FontWeight::MEDIUM)
                            .tabular(),
                    )
                    .child(value),
            )
    }
}

pub struct PageCard {
    key: Key,
    title: &'static str,
    line: &'static str,
    children: Vec<AnyElement>,
}

component!(PageCard);
ndekoui_gpui::default_new!(PageCard);

#[allow(dead_code)]
impl PageCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: "",
            line: "",
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn line(mut self, line: &'static str) -> Self {
        self.line = line;
        self
    }
}

impl ParentElement for PageCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PageCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            line,
            children,
            ..
        } = self;

        div()
            .look(cn([
                card_look(),
                Look::new()
                    .mx_auto()
                    .flex()
                    .w_full()
                    .max_w(rems(28.0))
                    .flex_col()
                    .gap_5()
                    .p_5(),
            ]))
            .role(Role::Region)
            .aria_label(title)
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_base()
                                    .line_height(rems(1.5))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(line),
                    ),
            )
            .children(children)
    }
}

use ndekoui_gpui::icons::SearchIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;

use super::data::ProductKind;
use super::glyphs::icon_of_product;
use super::model::{Stage, StockLevel};

fn variant_of_stage(stage: Stage) -> BadgeVariant {
    match stage {
        Stage::New => BadgeVariant::Warning,
        Stage::Packed => BadgeVariant::Default,
        Stage::Shipped => BadgeVariant::Info,
        Stage::Delivered => BadgeVariant::Success,
        Stage::Cancelled => BadgeVariant::Secondary,
    }
}

fn variant_of_level(level: StockLevel) -> BadgeVariant {
    match level {
        StockLevel::Good => BadgeVariant::Success,
        StockLevel::Low => BadgeVariant::Warning,
        StockLevel::Out => BadgeVariant::Destructive,
    }
}

pub struct StageBadge {
    key: Key,
    stage: Stage,
}

component!(StageBadge);

#[allow(dead_code)]
impl StageBadge {
    #[track_caller]
    pub fn new(stage: Stage) -> Self {
        Self {
            key: Key::here(),
            stage,
        }
    }
}

impl RenderOnce for StageBadge {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { stage, .. } = self;

        Badge::new()
            .variant(variant_of_stage(stage))
            .child(stage.label())
    }
}

pub struct LevelBadge {
    key: Key,
    level: StockLevel,
}

component!(LevelBadge);

#[allow(dead_code)]
impl LevelBadge {
    #[track_caller]
    pub fn new(level: StockLevel) -> Self {
        Self {
            key: Key::here(),
            level,
        }
    }
}

impl RenderOnce for LevelBadge {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { level, .. } = self;

        Badge::new()
            .variant(variant_of_level(level))
            .child(level.label())
    }
}

pub struct ProductTile {
    key: Key,
    kind: ProductKind,
}

component!(ProductTile);

#[allow(dead_code)]
impl ProductTile {
    #[track_caller]
    pub fn new(kind: ProductKind) -> Self {
        Self {
            key: Key::here(),
            kind,
        }
    }
}

impl RenderOnce for ProductTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { kind, .. } = self;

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
                    .rounded(theme().radius_lg)
                    .svg_look(|look| look.size_4()),
            )
            .data("aria-hidden", true)
            .child(icon_of_product(kind).draw().into_any_element())
    }
}

pub struct SearchField {
    key: Key,
    label: &'static str,
    value: String,
    on_change: EventHandler<String>,
}

component!(SearchField);
ndekoui_gpui::default_new!(SearchField);

#[allow(dead_code)]
impl SearchField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: String::new(),
            on_change: Callback::new(|_| {}),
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

    pub fn on_change(mut self, on_change: impl Fn(String) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for SearchField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            on_change,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .relative()
                    .w_full()
                    .min_w_0()
                    .at_container(px(672.0), |look| look.max_w_64()),
            )
            .child(
                SearchIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .pointer_events_none()
                        .absolute()
                        .left_2p5()
                        .top_1_2()
                        .z(10)
                        .size_3p5()
                        .translate_y(relative(-0.5)),
                ),
            )
            .child(
                Input::new()
                    .look(Look::new().pl_8())
                    .r#type("search")
                    .aria_label(label)
                    .placeholder(label)
                    .value(value)
                    .on_value_change(move |text: String| on_change.call(text)),
            )
    }
}

pub struct EmptyList {
    key: Key,
    title: &'static str,
    line: &'static str,
    action: &'static str,
    on_action: EventHandler<()>,
}

component!(EmptyList);
ndekoui_gpui::default_new!(EmptyList);

#[allow(dead_code)]
impl EmptyList {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: "",
            line: "",
            action: "",
            on_action: Callback::new(|_| {}),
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

    pub fn action(mut self, action: &'static str) -> Self {
        self.action = action;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(()) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for EmptyList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            line,
            action,
            on_action,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_1()
                    .px_6()
                    .py(rems(3.5))
                    .text_center(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .max_w_72()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(line),
            )
            .child(
                Button::new()
                    .look(Look::new().mt_3())
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_| on_action.call(()))
                    .child(action),
            )
    }
}

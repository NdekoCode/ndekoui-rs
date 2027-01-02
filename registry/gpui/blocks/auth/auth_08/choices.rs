#![allow(dead_code, reason = "a page uses only some of the choices")]

use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

fn chip_choice_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .bg(theme().card)
        .text_color(theme().muted_foreground)
        .relative()
        .flex()
        .h_8()
        .cursor_pointer()
        .items_center()
        .rounded_full()
        .px_3()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .active(|look| look.scale(0.97))
        .has_data("checked", |look| {
            look.bg(theme().primary.opacity(0.08))
                .text_color(theme().primary_ink)
                .ring_color(theme().primary.opacity(0.4))
        })
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .motion_reduce(|look| look.active(|look| look.scale(1.0)))
}

fn swatch_look() -> Look {
    Look::new()
        .group("group")
        .relative()
        .flex()
        .size_7()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::MOVE, 150, Curve::Default)
        .active(|look| look.scale(0.94))
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .motion_reduce(|look| look.active(|look| look.scale(1.0)))
}

fn swatch_check_look() -> Look {
    Look::new()
        .size_3p5()
        .scale(0.6)
        .text_color(white())
        .opacity(0.0)
        .transition(Moves::MOVE | Moves::OPACITY, 150, Curve::Default)
        .group_data("group", "has-checked", |look| look.scale(1.0).opacity(1.0))
}

pub fn hidden_radio_look() -> Look {
    Look::new().absolute().inset_0().size_full().opacity(0.0)
}

pub const COLORS: [(&str, &str); 5] = [
    (
        "First colour",
        "color-mix(in oklab, var(--series-1) 82%, black)",
    ),
    (
        "Second colour",
        "color-mix(in oklab, var(--series-2) 82%, black)",
    ),
    (
        "Third colour",
        "color-mix(in oklab, var(--series-3) 82%, black)",
    ),
    (
        "Fourth colour",
        "color-mix(in oklab, var(--series-4) 82%, black)",
    ),
    (
        "Fifth colour",
        "color-mix(in oklab, var(--series-5) 82%, black)",
    ),
];

pub struct ChoiceChips {
    key: Key,
    label: &'static str,
    options: &'static [&'static str],
    value: Signal<String>,
}

component!(ChoiceChips);

#[allow(dead_code)]
impl ChoiceChips {
    #[track_caller]
    pub fn new(options: &'static [&'static str], value: Signal<String>) -> Self {
        Self {
            key: Key::here(),
            label: "",
            options,
            value,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for ChoiceChips {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            options,
            value,
            ..
        } = self;

        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(label),
            )
            .child(
                RadioGroup::new()
                    .look(Look::new().flex().flex_wrap().gap_1p5())
                    .aria_label(label)
                    .value(value())
                    .on_value_change(move |next: String| value.set(next))
                    .children(options.iter().copied().map(|option| {
                        html::label()
                            .key(option)
                            .look(chip_choice_look())
                            .child(
                                RadioGroupItem::new()
                                    .look(hidden_radio_look())
                                    .value(option),
                            )
                            .child(option)
                    })),
            )
    }
}

pub struct ColorChoice {
    key: Key,
    label: &'static str,
    value: Signal<String>,
}

component!(ColorChoice);

#[allow(dead_code)]
impl ColorChoice {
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

impl RenderOnce for ColorChoice {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { label, value, .. } = self;

        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(label),
            )
            .child(
                RadioGroup::new()
                    .look(Look::new().flex().flex_wrap().gap_2())
                    .aria_label(label)
                    .value(value())
                    .on_value_change(move |next: String| value.set(next))
                    .children(COLORS.into_iter().map(|(name, color)| {
                        html::label()
                            .key(color)
                            .look(cn([swatch_look(), Look::new().bg(css_color(color))]))
                            .child(
                                RadioGroupItem::new()
                                    .look(hidden_radio_look())
                                    .value(color)
                                    .aria_label(name),
                            )
                            .child(CheckIcon::new().look(swatch_check_look()).stroke_width(2.5))
                    })),
            )
    }
}

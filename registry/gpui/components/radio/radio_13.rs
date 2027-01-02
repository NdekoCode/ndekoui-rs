use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

#[derive(Clone)]
struct CoreOption {
    value: &'static str,
    label: &'static str,
    disabled: Option<bool>,
}

const CORE_OPTIONS: &[CoreOption] = &[
    CoreOption {
        value: "2",
        label: "2 CPU",
        disabled: None,
    },
    CoreOption {
        value: "4",
        label: "4 CPU",
        disabled: None,
    },
    CoreOption {
        value: "6",
        label: "6 CPU",
        disabled: None,
    },
    CoreOption {
        value: "8",
        label: "8 CPU",
        disabled: None,
    },
    CoreOption {
        value: "12",
        label: "12 CPU",
        disabled: None,
    },
    CoreOption {
        value: "16",
        label: "16 CPU",
        disabled: Some(true),
    },
];

fn core_tile_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .cursor_pointer()
        .flex_col()
        .items_center()
        .rounded(theme().radius_lg)
        .bg(theme().card)
        .px_2()
        .py_3()
        .text_center()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().border)
        .transition(Moves::SHADOW, 150, Curve::Default)
        .has_data("checked", |look| {
            look.shadow_css(&[
                BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0)),
                BoxShadow::new(px(0.0), px(6.0), theme().primary.opacity(0.35))
                    .blur_radius(px(16.0))
                    .spread_radius(px(-8.0)),
            ])
            .ring_color(theme().primary.opacity(0.45))
        })
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .has_data("disabled", |look| look.cursor_not_allowed().opacity(0.5))
}

pub struct Radio13 {
    key: Key,
}

component!(Radio13);
ndekoui_gpui::default_new!(Radio13);

#[allow(dead_code)]
impl Radio13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Radio13 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().w_full().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .text_size(px(13.0))
                            .line_height(relative(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("CPU cores"),
            )
            .child(
                RadioGroup::new()
                    .look(Look::new().grid_cols(3).gap_2())
                    .default_value("2")
                    .children(CORE_OPTIONS.iter().map(|option| {
                        html::label()
                            .key(option.value)
                            .look(core_tile_look())
                            .child(
                                RadioGroupItem::new()
                                    .look(Look::new().sr_only())
                                    .value(option.value)
                                    .disabled(option.disabled.unwrap_or_default()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .text_size(px(13.0))
                                            .line_height(relative(1.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .tabular(),
                                    )
                                    .child(option.label),
                            )
                    })),
            )
    }
}

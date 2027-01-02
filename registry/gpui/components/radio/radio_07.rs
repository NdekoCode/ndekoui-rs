use ndekoui_gpui::css::css_color;
use ndekoui_gpui::prelude::*;

use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

#[derive(Clone)]
struct Swatche {
    value: &'static str,
    label: &'static str,
    color: &'static str,
}

const SWATCHES: [Swatche; 6] = [
    Swatche {
        value: "indigo",
        label: "Indigo",
        color: "var(--primary)",
    },
    Swatche {
        value: "blue",
        label: "Blue",
        color: "var(--info)",
    },
    Swatche {
        value: "green",
        label: "Green",
        color: "var(--success)",
    },
    Swatche {
        value: "amber",
        label: "Amber",
        color: "var(--warning)",
    },
    Swatche {
        value: "red",
        label: "Red",
        color: "var(--destructive)",
    },
    Swatche {
        value: "grey",
        label: "Grey",
        color: "var(--muted-foreground)",
    },
];

fn swatch_look() -> Look {
    Look::new()
        .size_6()
        .using(|look, vars| look.bg(vars.color("swatch")))
        .shadow_none()
        .using(|look, vars| {
            look.ring_color(mix(black(), vars.color("swatch"), 0.15))
                .var("swatch-ring", mix(black(), vars.color("swatch"), 0.15))
        })
        .when_data("checked", |look| {
            look.using(|look, vars| {
                look.bg(vars.color("swatch"))
                    .ring_color(mix(black(), vars.color("swatch"), 0.15))
            })
        })
        .dark(|look| {
            look.using(|look, vars| {
                look.ring_color(mix(white(), vars.color("swatch"), 0.15))
                    .bg(vars.color("swatch"))
                    .var("swatch-ring", mix(white(), vars.color("swatch"), 0.15))
            })
            .when_data("checked", |look| {
                look.using(|look, vars| look.ring_color(mix(white(), vars.color("swatch"), 0.15)))
            })
        })
        .descendants("slot=radio-group-indicator", |look| look.size_2())
}

pub struct Radio07 {
    key: Key,
}

component!(Radio07);
ndekoui_gpui::default_new!(Radio07);

#[allow(dead_code)]
impl Radio07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Radio07 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .text_size(px(13.0))
                            .line_height(relative(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Label colour"),
            )
            .child(
                RadioGroup::new()
                    .look(Look::new().flex().gap_1p5())
                    .default_value("indigo")
                    .children(SWATCHES.iter().map(|swatch| {
                        let swatch_style = Look::new().var("swatch", css_color(swatch.color));
                        RadioGroupItem::new()
                            .key(swatch.value)
                            .look(cn([swatch_style, swatch_look()]))
                            .value(swatch.value)
                            .aria_label(swatch.label)
                            .into_any_element()
                    })),
            )
    }
}

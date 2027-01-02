use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

#[derive(Clone)]
struct Location {
    value: &'static str,
    label: &'static str,
}

const LOCATIONS: [Location; 3] = [
    Location {
        value: "usa",
        label: "USA",
    },
    Location {
        value: "uk",
        label: "UK",
    },
    Location {
        value: "france",
        label: "France",
    },
];

fn location_chip_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .bg(theme().card)
        .p_3()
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
}

pub struct Radio14 {
    key: Key,
}

component!(Radio14);
ndekoui_gpui::default_new!(Radio14);

#[allow(dead_code)]
impl Radio14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Radio14 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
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
                    .child("Server location"),
            )
            .child(
                RadioGroup::new()
                    .look(Look::new().flex().flex_wrap().gap_2())
                    .default_value("usa")
                    .children(LOCATIONS.iter().map(|location| {
                        let item_id = format!("{id}-{}", location.value);
                        div()
                            .id(location.value)
                            .look(location_chip_look())
                            .child(
                                RadioGroupItem::new()
                                    .look(Look::new().after(|look| look.absolute().inset_0()))
                                    .value(location.value)
                                    .id(item_id.clone()),
                            )
                            .child(Label::new().r#for(item_id).child(location.label))
                            .into_any_element()
                    })),
            )
    }
}

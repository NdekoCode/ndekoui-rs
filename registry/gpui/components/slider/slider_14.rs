use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::{Slider, SliderThumbValue};

fn bubble_look() -> Look {
    Look::new()
        .mb_2p5()
        .rounded(theme().radius_lg)
        .bg(transparent_black())
        .px_2()
        .py_1()
        .text_color(theme().popover_foreground)
        .var("bubble-top", theme().popover)
        .var("bubble-bottom", mix(theme().popover, theme().primary, 0.91))
        .gradient(
            180.0,
            &[
                (theme().popover, 0.0),
                (mix(theme().popover, theme().primary, 0.91), 1.0),
            ],
        )
        .ring(theme().hairline, theme().border)
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(4.0), black().opacity(0.06))
                .blur_radius(px(6.0))
                .spread_radius(px(-1.0)),
            BoxShadow::new(px(0.0), px(2.0), black().opacity(0.06))
                .blur_radius(px(4.0))
                .spread_radius(px(-2.0)),
        ])
}

const STOP_LABELS: [&str; 3] = ["First stop", "Middle stop", "Last stop"];

const INITIAL_STOPS: [f64; 3] = [25.0, 50.0, 100.0];

fn stop_text_of(stops: &[f64], index: usize) -> String {
    let stop = stops.get(index);
    let value = stop.copied().unwrap_or_default();
    format!("{value}%")
}

pub struct Slider14 {
    key: Key,
}

component!(Slider14);
ndekoui_gpui::default_new!(Slider14);

#[allow(dead_code)]
impl Slider14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider14 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let stops = use_signal(window, cx, || INITIAL_STOPS.to_vec());
        let slider_value = stops();
        let thumb_labels: Vec<String> = STOP_LABELS.iter().map(|label| label.to_string()).collect();
        let change_stops = {
            let stops = stops.clone();
            move |values: Vec<f64>| stops.set(values)
        };
        let render_stop = move |index: usize| {
            let text = stop_text_of(&stops.read(), index);
            SliderThumbValue::new()
                .look(bubble_look())
                .child(text)
                .into_any_element()
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w_80()
                    .flex_col()
                    .gap_3()
                    .px_3(),
            )
            .child(Label::new().child("Gradient stops"))
            .child(
                Slider::new()
                    .value(slider_value)
                    .on_value_change(change_stops)
                    .thumb_labels(thumb_labels)
                    .thumb_content(Callback::new(render_stop)),
            )
    }
}

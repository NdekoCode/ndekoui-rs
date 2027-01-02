use ndekoui_gpui::prelude::*;

use crate::components::core::dotted_map::{DottedMap, DottedMapMarker};

fn office(name: &str, lat: f64, lng: f64) -> DottedMapMarker {
    DottedMapMarker {
        lat,
        lng,
        label: Some(name.to_string()),
        pulse: None,
    }
}

fn offices() -> Vec<DottedMapMarker> {
    vec![
        office("Kinshasa", -4.44, 15.27),
        office("Lisbon", 38.72, -9.14),
        office("Montreal", 45.5, -73.57),
        office("Nairobi", -1.29, 36.82),
        office("Singapore", 1.35, 103.82),
    ]
}

pub struct DottedMapOffices {
    key: Key,
}

component!(DottedMapOffices);
ndekoui_gpui::default_new!(DottedMapOffices);

#[allow(dead_code)]
impl DottedMapOffices {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DottedMapOffices {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(42.0))
                    .flex_col()
                    .gap_3()
                    .px_4()
                    .py_10(),
            )
            .child(
                DottedMap::new()
                    .markers(offices())
                    .pulse(true)
                    .label("World map with the five offices of a fictional company"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_center()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Illustrative: the offices of a fictional company"),
            )
    }
}

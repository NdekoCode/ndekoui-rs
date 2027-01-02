use ndekoui_gpui::prelude::*;

use crate::components::core::globe::{Globe, GlobeArc, GlobeLocation, GlobeMarker};

const KINSHASA: GlobeLocation = (-4.44, 15.27);

const LAGOS: GlobeLocation = (6.52, 3.38);

const LISBON: GlobeLocation = (38.72, -9.14);

const MONTREAL: GlobeLocation = (45.5, -73.57);

const NAIROBI: GlobeLocation = (-1.29, 36.82);

const SINGAPORE: GlobeLocation = (1.35, 103.82);

fn city(name: &str, location: GlobeLocation) -> GlobeMarker {
    GlobeMarker {
        location,
        size: None,
        label: Some(name.to_string()),
    }
}

fn cities() -> Vec<GlobeMarker> {
    let home = GlobeMarker {
        size: Some(0.07),
        ..city("Kinshasa", KINSHASA)
    };
    vec![
        home,
        city("Lagos", LAGOS),
        city("Lisbon", LISBON),
        city("Montreal", MONTREAL),
        city("Nairobi", NAIROBI),
        city("Singapore", SINGAPORE),
    ]
}

fn routes() -> Vec<GlobeArc> {
    vec![
        GlobeArc {
            from: KINSHASA,
            to: LISBON,
        },
        GlobeArc {
            from: KINSHASA,
            to: NAIROBI,
        },
        GlobeArc {
            from: LISBON,
            to: MONTREAL,
        },
    ]
}

pub struct GlobeCities {
    key: Key,
}

component!(GlobeCities);
ndekoui_gpui::default_new!(GlobeCities);

#[allow(dead_code)]
impl GlobeCities {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for GlobeCities {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .py_6(),
            )
            .child(
                Globe::new()
                    .look(Look::new().max_w(px(420.0)))
                    .markers(cities())
                    .arcs(routes())
                    .label("Globe showing the six cities of a fictional team"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Illustrative: the cities of a fictional team"),
            )
    }
}

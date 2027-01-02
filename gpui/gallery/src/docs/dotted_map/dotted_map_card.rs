use ndekoui_gpui::prelude::*;

use crate::components::core::dotted_map::{DottedMap, DottedMapMarker};

const SESSIONS: [DottedMapMarker; 6] = [
    DottedMapMarker {
        lat: 48.86,
        lng: 2.35,
        label: None,
        pulse: Some(true),
    },
    DottedMapMarker {
        lat: 6.52,
        lng: 3.38,
        label: None,
        pulse: None,
    },
    DottedMapMarker {
        lat: -23.55,
        lng: -46.63,
        label: None,
        pulse: None,
    },
    DottedMapMarker {
        lat: 19.08,
        lng: 72.88,
        label: None,
        pulse: Some(true),
    },
    DottedMapMarker {
        lat: 35.68,
        lng: 139.69,
        label: None,
        pulse: None,
    },
    DottedMapMarker {
        lat: 40.71,
        lng: -74.01,
        label: None,
        pulse: None,
    },
];

pub struct DottedMapCard {
    key: Key,
}

component!(DottedMapCard);
ndekoui_gpui::default_new!(DottedMapCard);

#[allow(dead_code)]
impl DottedMapCard {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DottedMapCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .w_full()
                    .max_w(rems(28.0))
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Open sessions"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Illustrative"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_0p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Six cities, two of them active in the last minute"),
            )
            .child(
                DottedMap::new()
                    .look(Look::new().mt_4())
                    .markers(SESSIONS.to_vec())
                    .dot_size(0.45)
                    .dot_look(Look::new().text_color(theme().foreground.opacity(0.15)))
                    .label("World map with six open sessions, two of them active"),
            )
    }
}

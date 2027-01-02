use ndekoui_gpui::prelude::*;

use crate::components::core::globe::{Globe, GlobeLocation, GlobeMarker};
use crate::components::ui::toggle::{ToggleSize, ToggleVariant};
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

const CITIES: [(&str, GlobeLocation); 4] = [
    ("Kinshasa", (-4.44, 15.27)),
    ("Montreal", (45.5, -73.57)),
    ("Singapore", (1.35, 103.82)),
    ("São Paulo", (-23.55, -46.63)),
];

fn marker_of((name, location): (&str, GlobeLocation)) -> GlobeMarker {
    GlobeMarker {
        location,
        size: None,
        label: Some(name.to_string()),
    }
}

fn location_of(chosen: &[String]) -> Option<GlobeLocation> {
    let chosen_name = chosen.first()?;
    let city = CITIES.iter().find(|(name, _)| name == chosen_name);
    city.map(|(_, location)| *location)
}

pub struct GlobeFocus {
    key: Key,
}

component!(GlobeFocus);
ndekoui_gpui::default_new!(GlobeFocus);

#[allow(dead_code)]
impl GlobeFocus {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for GlobeFocus {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chosen = use_signal(window, cx, || vec![CITIES[0].0.to_string()]);
        let focus = location_of(&chosen.read());
        let markers = CITIES.map(marker_of);

        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .flex_col()
                    .items_center()
                    .gap_4()
                    .py_6(),
            )
            .child(
                ToggleGroup::new()
                    .variant(ToggleVariant::Outline)
                    .size(ToggleSize::Sm)
                    .value(chosen())
                    .on_value_change(move |next: Vec<String>| chosen.set(next))
                    .aria_label("City to show")
                    .children(
                        CITIES.into_iter().map(|(name, _)| {
                            ToggleGroupItem::new().key(name).value(name).child(name)
                        }),
                    ),
            )
            .child(
                Globe::new()
                    .look(Look::new().max_w(px(380.0)))
                    .markers(markers.to_vec())
                    .focus(focus)
                    .label("Globe turning to the chosen city"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Press the chosen city again to let the globe turn on its own"),
            )
    }
}

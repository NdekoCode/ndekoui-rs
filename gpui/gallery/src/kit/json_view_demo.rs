use ndekoui_gpui::json::JsonValue;
use ndekoui_gpui::prelude::*;

use crate::components::ui::json_view::JsonView;

fn sample_result() -> JsonValue {
    JsonValue::object([
        ("vendor", JsonValue::from("Brightmoor Supply")),
        ("lines", JsonValue::from(1284)),
        ("aboveList", JsonValue::from(6)),
        ("credit", JsonValue::from(1840.2)),
        ("sent", JsonValue::from(true)),
    ])
}

pub struct JsonViewDemo {
    key: Key,
}

component!(JsonViewDemo);
ndekoui_gpui::default_new!(JsonViewDemo);

#[allow(dead_code)]
impl JsonViewDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for JsonViewDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        JsonView::new()
            .look(Look::new().w_full().max_w_80())
            .value(sample_result())
    }
}

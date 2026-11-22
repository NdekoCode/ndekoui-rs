//! The JSON view's demo, as `app/kit/_demos/ai-live.tsx` draws it in
//! ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::json::JsonValue;

use crate::components::ui::json_view::JsonView;

/// A tool's result: `SAMPLE_RESULT`.
fn sample_result() -> JsonValue {
    JsonValue::object([
        ("vendor", JsonValue::from("Brightmoor Supply")),
        ("lines", JsonValue::from(1284)),
        ("aboveList", JsonValue::from(6)),
        ("credit", JsonValue::from(1840.2)),
        ("sent", JsonValue::from(true)),
    ])
}

/// A tool's result as JSON.
#[component]
pub fn JsonViewDemo() -> Element {
    rsx! {
        JsonView { value: sample_result(), class: "w-full max-w-xs" }
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> Element {
    rsx! {
        JsonViewDemo {}
    }
}

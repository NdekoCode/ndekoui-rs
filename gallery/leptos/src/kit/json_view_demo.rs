use leptos::prelude::*;
use ndekoui_leptos::json::JsonValue;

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

#[component]
pub fn JsonViewDemo() -> impl IntoView {
    view! { <JsonView value=sample_result() class="w-full max-w-xs" /> }
}

pub fn render() -> AnyView {
    view! { <JsonViewDemo /> }.into_any()
}

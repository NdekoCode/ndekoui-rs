//! The native select's demo, as `app/kit/_demos/forms-demos.tsx` draws it
//! in ndekoui.

use dioxus::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// The time zones the demo offers, as label and value.
const TIME_ZONES: [(&str, &str); 6] = [
    ("Berlin", "europe-berlin"),
    ("Kinshasa", "africa-kinshasa"),
    ("Lagos", "africa-lagos"),
    ("New York", "america-new-york"),
    ("São Paulo", "america-sao-paulo"),
    ("Tokyo", "asia-tokyo"),
];

/// The zone selected when the demo mounts.
const DEFAULT_ZONE: &str = "europe-berlin";

/// A labelled native select of time zones, Berlin first.
#[component]
pub fn SelectNativeDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-1.5",
            Label { r#for: "kit-native-time-zone", "Time zone" }
            SelectNative { id: "kit-native-time-zone",
                for (label, value) in TIME_ZONES {
                    option { value, selected: value == DEFAULT_ZONE, {label} }
                }
            }
        }
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> Element {
    rsx! {
        SelectNativeDemo {}
    }
}

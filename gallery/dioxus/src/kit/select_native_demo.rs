use dioxus::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

const TIME_ZONES: [(&str, &str); 6] = [
    ("Berlin", "europe-berlin"),
    ("Kinshasa", "africa-kinshasa"),
    ("Lagos", "africa-lagos"),
    ("New York", "america-new-york"),
    ("São Paulo", "america-sao-paulo"),
    ("Tokyo", "asia-tokyo"),
];

const DEFAULT_ZONE: &str = "europe-berlin";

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

pub fn render() -> Element {
    rsx! {
        SelectNativeDemo {}
    }
}

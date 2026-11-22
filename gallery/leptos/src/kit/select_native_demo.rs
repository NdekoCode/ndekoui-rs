//! The native select's demo, as `app/kit/_demos/forms-demos.tsx` draws it
//! in ndekoui.

use leptos::prelude::*;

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
pub fn SelectNativeDemo() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs flex-col gap-1.5">
            <Label attr:r#for="kit-native-time-zone">"Time zone"</Label>
            <SelectNative attr:id="kit-native-time-zone">
                {TIME_ZONES
                    .iter()
                    .map(|(label, value)| {
                        let is_default = *value == DEFAULT_ZONE;
                        view! {
                            <option value=*value selected=is_default>
                                {*label}
                            </option>
                        }
                    })
                    .collect_view()}
            </SelectNative>
        </div>
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> AnyView {
    view! { <SelectNativeDemo /> }.into_any()
}

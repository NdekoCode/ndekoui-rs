use leptos::prelude::*;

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

pub fn render() -> AnyView {
    view! { <SelectNativeDemo /> }.into_any()
}

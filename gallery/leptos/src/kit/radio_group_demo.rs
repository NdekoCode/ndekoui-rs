//! The radio group's demo, as `app/kit/_demos/forms-demos.tsx` draws it in
//! ndekoui.

use leptos::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

/// Three labelled digest frequencies, the weekly one picked.
#[component]
pub fn RadioGroupDemo() -> impl IntoView {
    view! {
        <RadioGroup default_value="weekly" attr:aria-label="Digest frequency">
            <Label>
                <RadioGroupItem value="daily" />
                "Daily digest"
            </Label>
            <Label>
                <RadioGroupItem value="weekly" />
                "Weekly digest"
            </Label>
            <Label>
                <RadioGroupItem value="never" />
                "No digest"
            </Label>
        </RadioGroup>
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> AnyView {
    view! { <RadioGroupDemo /> }.into_any()
}

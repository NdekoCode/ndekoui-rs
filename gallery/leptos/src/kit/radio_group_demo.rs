use leptos::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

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

pub fn render() -> AnyView {
    view! { <RadioGroupDemo /> }.into_any()
}

//! The checkbox's demo, as `app/kit/_demos/forms-demos.tsx` draws it in
//! ndekoui.

use leptos::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

/// Three labelled checkboxes: ticked, clear, and ticked but disabled.
#[component]
pub fn CheckboxDemo() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-3">
            <Label>
                <Checkbox default_checked=true />
                "Email me when a task is assigned"
            </Label>
            <Label>
                <Checkbox />
                "Include weekends in estimates"
            </Label>
            <Label>
                <Checkbox disabled=true default_checked=true />
                "Sync with my calendar"
            </Label>
        </div>
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> AnyView {
    view! { <CheckboxDemo /> }.into_any()
}

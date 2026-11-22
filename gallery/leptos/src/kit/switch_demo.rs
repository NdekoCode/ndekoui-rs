//! The switch's demo, as `app/kit/_demos/forms-demos.tsx` draws it in
//! ndekoui.

use leptos::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

/// Three labelled switches: on, off, and off but disabled.
#[component]
pub fn SwitchDemo() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-3">
            <Label>
                <Switch default_checked=true />
                "Show weekends"
            </Label>
            <Label>
                <Switch />
                "Send a daily digest"
            </Label>
            <Label>
                <Switch disabled=true />
                "Share with guests"
            </Label>
        </div>
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> AnyView {
    view! { <SwitchDemo /> }.into_any()
}

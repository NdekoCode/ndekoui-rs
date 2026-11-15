//! The demos of the forms group, as `app/kit/_demos/forms-demos.tsx` draws
//! them in ndekoui.

use leptos::prelude::*;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::input::Input;

/// An email field, a small search field, a large field with a value, and a
/// disabled one.
#[component]
pub fn InputDemo() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <Input attr:r#type="email" attr:placeholder="you@example.com" attr:aria-label="Email" />
            <Input
                attr:r#type="search"
                size=ControlSize::Sm
                attr:placeholder="Search tasks"
                attr:aria-label="Search tasks"
            />
            <Input size=ControlSize::Lg default_value="Atlas Studio" attr:aria-label="Workspace name" />
            <Input disabled=true default_value="atlas.example.com" attr:aria-label="Workspace address" />
        </div>
    }
}

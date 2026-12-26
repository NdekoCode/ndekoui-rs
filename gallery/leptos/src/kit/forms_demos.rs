use leptos::prelude::*;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::input::Input;
use crate::components::ui::textarea::Textarea;

const PROJECT_DESCRIPTION: &str = concat!(
    "New pages for pricing, docs and the changelog.",
    "\n",
    "The hero shows a live demo instead of a screenshot.",
);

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

#[component]
pub fn TextareaDemo() -> impl IntoView {
    view! {
        <Textarea
            class="max-w-xs"
            attr:aria-label="Project description"
            default_value=PROJECT_DESCRIPTION
        />
    }
}

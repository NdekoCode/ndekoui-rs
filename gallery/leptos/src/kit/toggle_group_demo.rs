//! The toggle group's demo, as `ToggleGroupDemo` in
//! `app/kit/_demos/actions-demos.tsx` draws it in ndekoui.

use leptos::prelude::*;

use crate::components::ui::toggle::ToggleVariant;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

/// A layout switch whose tint travels to the pressed item, and a set of
/// outlined filters that hold several values.
#[component]
pub fn ToggleGroupDemo() -> impl IntoView {
    let layouts = vec!["list".to_string()];
    let filters = vec!["assigned".to_string()];

    view! {
        <div class="flex flex-col items-center gap-4">
            <ToggleGroup travel=true default_value=layouts attr:aria-label="Layout">
                <ToggleGroupItem value="list">"List"</ToggleGroupItem>
                <ToggleGroupItem value="board">"Board"</ToggleGroupItem>
                <ToggleGroupItem value="timeline">"Timeline"</ToggleGroupItem>
            </ToggleGroup>
            <ToggleGroup
                variant=ToggleVariant::Outline
                multiple=true
                default_value=filters
                attr:aria-label="Filters"
            >
                <ToggleGroupItem value="assigned">"Assigned to me"</ToggleGroupItem>
                <ToggleGroupItem value="due">"Has a due date"</ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}

/// Draws the demo on its tile and its page.
pub fn render() -> AnyView {
    view! { <ToggleGroupDemo /> }.into_any()
}

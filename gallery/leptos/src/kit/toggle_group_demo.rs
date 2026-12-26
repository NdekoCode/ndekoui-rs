use leptos::prelude::*;

use crate::components::ui::toggle::ToggleVariant;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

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

pub fn render() -> AnyView {
    view! { <ToggleGroupDemo /> }.into_any()
}

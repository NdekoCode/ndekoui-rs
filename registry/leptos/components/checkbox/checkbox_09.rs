use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

struct Event {
    value: &'static str,
    label: &'static str,
}

const EVENTS: [Event; 3] = [
    Event {
        value: "comments",
        label: "Comments",
    },
    Event {
        value: "mentions",
        label: "Mentions",
    },
    Event {
        value: "status",
        label: "Status changes",
    },
];

fn event_of(event: &Event, id: String) -> impl IntoView + use<> {
    let item_id = format!("{id}-{}", event.value);
    let value = event.value;
    let text = event.label;
    view! {
        <div class="flex items-center gap-2">
            <Checkbox id=item_id.clone() value=value />
            <Label attr:r#for=item_id.clone()>{text}</Label>
        </div>
    }
}

/// Three checkboxes in a column for picking notifications.
#[component]
pub fn Checkbox09() -> impl IntoView {
    let id = use_id();
    let events = EVENTS.iter().map(|entry| event_of(entry, id.clone()));
    let events = events.collect_view();
    view! { <div role="group" aria-label="Notify me about" class="grid gap-3">{events}</div> }
}

use dioxus::prelude::*;
use ndekoui_dioxus::icons::SearchIcon;

use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;

use super::face::Face;
use super::model::{Office, Person, room_of};

const ROW: &str = "hover:bg-foreground/5 focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2 py-1.5 text-left outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-inset";

#[component]
fn PersonRow(person: Person, office: Signal<Office>) -> Element {
    let mut office = office;
    rsx! {
        li {
            button {
                r#type: "button",
                class: ROW,
                onclick: move |_| office.write().select(person.room),
                Face { name: person.name, status: person.status }
                span { class: "min-w-0 flex-1",
                    span { class: "block truncate text-[13px] font-medium", "{person.name}" }
                    span { class: "text-muted-foreground block truncate text-xs", "{room_of(person.room).name}, {person.doing}" }
                }
                span { class: "sr-only", "{person.status.label()}" }
            }
        }
    }
}

#[component]
pub fn People(office: Signal<Office>) -> Element {
    let mut office = office;
    let people = office.read().found_people();
    let query = office.read().query.clone();
    rsx! {
        div { class: "flex min-h-0 flex-1 flex-col gap-2",
            div { class: "relative px-1", onkeydown: move |event: KeyboardEvent| event.stop_propagation(),
                SearchIcon { class: "text-muted-foreground pointer-events-none absolute top-1/2 left-3.5 size-4 -translate-y-1/2" }
                Input {
                    r#type: "search",
                    aria_label: "Find someone",
                    placeholder: "Find someone",
                    value: query,
                    on_value_change: move |text: String| office.write().query = text,
                    class: "pl-8",
                }
            }
            if people.is_empty() {
                EmptyState { title: "Nobody by that name", description: "Try a first name or a team." }
            }
            ul { class: "flex min-h-0 flex-1 flex-col gap-px overflow-y-auto px-1 pb-2",
                for person in people {
                    PersonRow { key: "{person.id}", person, office }
                }
            }
        }
    }
}

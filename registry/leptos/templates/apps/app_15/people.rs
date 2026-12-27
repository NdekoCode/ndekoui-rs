use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::SearchIcon;

use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;

use super::face::Face;
use super::model::{Office, Person, room_of};

const ROW: &str = "hover:bg-foreground/5 focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2 py-1.5 text-left outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-inset";

#[component]
fn PersonRow(person: Person, office: RwSignal<Office>) -> impl IntoView {
    view! {
        <li>
            <button
                type="button"
                class=ROW
                on:click=move |_| office.update(|office| office.select(person.room))
            >
                <Face name=person.name status=person.status />
                <span class="min-w-0 flex-1">
                    <span class="block truncate text-[13px] font-medium">{person.name}</span>
                    <span class="text-muted-foreground block truncate text-xs">
                        {room_of(person.room).name} ", " {person.doing}
                    </span>
                </span>
                <span class="sr-only">{person.status.label()}</span>
            </button>
        </li>
    }
}

#[component]
pub fn People(office: RwSignal<Office>) -> impl IntoView {
    let people = Memo::new(move |_| office.with(Office::found_people));
    let is_empty = move || people.with(Vec::is_empty);
    let query = Signal::derive(move || office.with(|office| office.query.clone()));
    view! {
        <div class="flex min-h-0 flex-1 flex-col gap-2">
            <div
                class="relative px-1"
                on:keydown=move |event: ev::KeyboardEvent| event.stop_propagation()
            >
                <SearchIcon class="text-muted-foreground pointer-events-none absolute top-1/2 left-3.5 size-4 -translate-y-1/2" />
                <Input
                    attr:r#type="search"
                    attr:aria-label="Find someone"
                    attr:placeholder="Find someone"
                    value=query
                    on_value_change=move |text: String| office.update(|office| office.query = text)
                    class="pl-8"
                />
            </div>
            <Show when=is_empty>
                <EmptyState
                    title="Nobody by that name"
                    description="Try a first name or a team."
                />
            </Show>
            <ul class="flex min-h-0 flex-1 flex-col gap-px overflow-y-auto px-1 pb-2">
                <For
                    each=move || people.get()
                    key=|person| (person.id, room_of(person.room).name)
                    let:person
                >
                    <PersonRow person=person office=office />
                </For>
            </ul>
        </div>
    }
}

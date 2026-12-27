use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CoffeeIcon, LeafIcon, LockIcon, PhoneIcon, VolumeXIcon};

use super::data::ROOMS;
use super::face::Face;
use super::model::{ME, Office, Room, RoomId, people_text_of};

const ROOM: &str = "bg-card focus-visible:ring-ring/25 flex cursor-pointer flex-col items-start gap-2 overflow-hidden rounded-xl p-3 text-left outline-none transition-[background-color,box-shadow] duration-200 focus-visible:ring-[3px] @3xl/floor:absolute @3xl/floor:top-(--y) @3xl/floor:left-(--x) @3xl/floor:h-(--h) @3xl/floor:w-(--w)";

const PERSON: &str = "transition-[opacity,scale] duration-300 starting:scale-75 starting:opacity-0 motion-reduce:transition-none";

fn room_look_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "ring-primary shadow-[0_1px_2px_rgb(0_0_0/0.04)] ring-2";
    }
    "hairline-ring ring-border hover:bg-foreground/[0.02]"
}

#[component]
fn RoomGlyph(id: RoomId) -> impl IntoView {
    match id {
        RoomId::Library => view! { <VolumeXIcon /> }.into_any(),
        RoomId::Focus => view! { <LockIcon /> }.into_any(),
        RoomId::Kitchen => view! { <CoffeeIcon /> }.into_any(),
        RoomId::Garden => view! { <LeafIcon /> }.into_any(),
        _ => ().into_any(),
    }
}

#[component]
fn RoomTile(room: Room, office: RwSignal<Office>) -> impl IntoView {
    let id = room.id;
    let people = Memo::new(move |_| office.with(|office| office.people_in(id)));
    let count = Memo::new(move |_| office.with(|office| office.head_count(id)));
    let is_mine = Memo::new(move |_| office.with(|office| office.my_room == id));
    let is_selected = Memo::new(move |_| office.with(|office| office.selected == Some(id)));
    let status = Signal::derive(move || office.with(|office| office.status));
    let has_call = Memo::new(move |_| {
        let is_calling = office.with(|office| office.call.is_some());
        is_calling && is_mine.get()
    });
    view! {
        <button
            type="button"
            data-room=room.name
            style=room.style()
            aria-pressed=move || is_selected.get().to_string()
            on:click=move |_| office.update(|office| office.select(id))
            class=move || cn(&[ROOM, room_look_of(is_selected.get())])
        >
            <span class="flex w-full items-center gap-1.5 text-[13px] font-medium">
                <span class="truncate">{room.name}</span>
                <span aria-hidden="true" class="text-muted-foreground [&_svg]:size-3.5">
                    <RoomGlyph id=id />
                </span>
                <Show when=move || has_call.get()>
                    <PhoneIcon class="text-primary-ink ml-auto size-3.5" />
                </Show>
            </span>
            <span class="text-muted-foreground -mt-2 text-xs tabular-nums">
                {move || people_text_of(count.get())}
            </span>
            <span class="flex flex-wrap gap-1.5 @3xl/floor:my-auto">
                <Show when=move || is_mine.get()>
                    <span class=cn(&["ring-primary rounded-full ring-2", PERSON])>
                        <Face name=ME status=status class="size-9" />
                    </span>
                </Show>
                <For each=move || people.get() key=|person| person.id let:person>
                    <span title=person.name class=PERSON>
                        <Face name=person.name status=person.status class="size-9" />
                    </span>
                </For>
            </span>
        </button>
    }
}

#[component]
pub fn Floor(office: RwSignal<Office>) -> impl IntoView {
    let tiles = ROOMS
        .into_iter()
        .map(|room| view! { <RoomTile room=room office=office /> })
        .collect_view();
    view! {
        <div class="@container/floor min-h-0 flex-1 overflow-y-auto p-3">
            <div
                role="group"
                aria-label="Floor plan"
                class="relative grid gap-2 @lg/floor:grid-cols-2 @3xl/floor:block @3xl/floor:h-full @3xl/floor:min-h-[30rem]"
            >
                {tiles}
            </div>
        </div>
    }
}

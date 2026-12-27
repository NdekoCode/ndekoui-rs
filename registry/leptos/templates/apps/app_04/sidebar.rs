use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, ChevronDownIcon, HashIcon, SearchIcon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;

use super::data::{ME, PEOPLE};
use super::dom::{focus_later, hold_typing};
use super::model::{PRESENCES, Presence, Room, presence_name_of, preview_of};
use super::parts::{Face, presence_tone_of};
use super::store::{Store, act};

const ROW: &str = "flex w-full min-w-0 cursor-pointer items-center gap-2.5 rounded-md px-2 text-start text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/25";

const PROFILE: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 flex w-full min-w-0 cursor-pointer items-center gap-2.5 rounded-lg p-2 text-start outline-none transition-colors duration-150 focus-visible:ring-[3px]";

fn show_room(store: Store, id: u32) {
    act(store, |chat| chat.show(id));
    focus_later("[aria-label=\"Back to the channels\"]");
}

fn row_tone_of(is_open: bool, is_unread: bool) -> &'static str {
    if is_open {
        return "bg-foreground/[0.07] font-medium";
    }
    if is_unread {
        return "font-semibold hover:bg-foreground/[0.04]";
    }
    "text-muted-foreground hover:bg-foreground/[0.04] hover:text-foreground"
}

fn unread_in(store: Store, id: u32) -> usize {
    store.with(|chat| {
        let room = chat.rooms.iter().find(|room| room.id == id);
        room.map_or(0, |room| room.unread)
    })
}

fn room_row(store: Store, room: Room) -> impl IntoView {
    let id = room.id;
    let is_open = Memo::new(move |_| store.with(|chat| chat.open == id));
    let unread = Memo::new(move |_| unread_in(store, id));
    let is_unread = move || unread.get() > 0;
    let mark = match room.person {
        Some(person) => view! { <Face store=store person=person class="size-6" /> }.into_any(),
        None => {
            view! { <HashIcon class="text-muted-foreground mx-1 size-4 shrink-0" /> }.into_any()
        }
    };
    view! {
        <li>
            <button
                type="button"
                aria-current=move || is_open.get().then_some("page")
                class=move || cn(&[ROW, "h-9", row_tone_of(is_open.get(), is_unread())])
                on:click=move |_| show_room(store, id)
            >
                {mark}
                <span class="min-w-0 flex-1 truncate">{room.name}</span>
                <Show when=is_unread>
                    <span class="bg-primary text-primary-foreground grid h-4.5 min-w-4.5 place-items-center rounded-full px-1 text-[11px] font-medium tabular-nums">
                        {move || unread.get()}
                        <span class="sr-only">" unread"</span>
                    </span>
                </Show>
            </button>
        </li>
    }
}

fn presence_item(
    store: Store,
    presence: Memo<Presence>,
    choice: Presence,
) -> impl IntoView + use<> {
    view! {
        <DropdownMenuItem on_click=move |_: ev::MouseEvent| {
            act(store, |chat| chat.presence = choice);
        }>
            <span class=cn(&["size-2 rounded-full", presence_tone_of(choice)])></span>
            <span class="flex-1">{presence_name_of(choice)}</span>
            <Show when=move || presence.get() == choice>
                <CheckIcon />
            </Show>
        </DropdownMenuItem>
    }
}

#[component]
fn Profile(store: Store) -> impl IntoView {
    let presence = Memo::new(move |_| store.with(|chat| chat.presence));
    let label = move || {
        format!(
            "Change your status, now {}",
            presence_name_of(presence.get())
        )
    };
    let choices = move || {
        let choices = PRESENCES.into_iter();
        let choices = choices.map(move |choice| presence_item(store, presence, choice));
        choices.collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=PROFILE attr:aria-label=label>
                <Face store=store person=ME class="size-8" />
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="truncate text-[13px] font-medium">{PEOPLE[ME].name}</span>
                    <span class="text-muted-foreground truncate text-xs">
                        {move || presence_name_of(presence.get())}
                    </span>
                </span>
                <ChevronDownIcon class="text-muted-foreground size-4 shrink-0" />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-52">{choices}</DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
fn RoomGroup(store: Store, title: &'static str, is_direct: bool) -> impl IntoView {
    let rooms = store.with_untracked(|chat| chat.rooms.clone()).into_iter();
    let rooms = rooms.filter(|room| room.person.is_some() == is_direct);
    let rows = rooms.map(|room| room_row(store, room));
    let rows = rows.collect_view();
    view! {
        <nav aria-label=title class="flex flex-col gap-1">
            <h2 class="text-muted-foreground px-2 text-xs font-medium">{title}</h2>
            <ul class="flex flex-col gap-px">{rows}</ul>
        </nav>
    }
}

fn hit_row(store: Store, id: u32) -> Option<impl IntoView> {
    let hit = store.with_untracked(|chat| chat.message_of(id).cloned())?;
    let room = store.with_untracked(|chat| chat.room_label(hit.room));
    let author = PEOPLE[hit.author].name;
    Some(view! {
        <li>
            <button
                type="button"
                class=cn(&[ROW, "hover:bg-foreground/[0.04] items-start py-2"])
                on:click=move |_| act(store, |chat| chat.go_to_hit(id))
            >
                <Avatar seed=author class="size-6 shrink-0" />
                <span class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <span class="text-muted-foreground truncate text-xs">
                        {format!("{author} in {room}")}
                    </span>
                    <span class="line-clamp-2">{preview_of(&hit)}</span>
                </span>
            </button>
        </li>
    })
}

#[component]
fn Hits(store: Store) -> impl IntoView {
    let hits = Memo::new(move |_| store.with(|chat| chat.hits()));
    let empty = || {
        view! {
            <p class="text-muted-foreground px-2 py-10 text-center text-[13px] text-balance">
                "No message matches. Try a name or fewer words."
            </p>
        }
    };
    view! {
        <Show when=move || hits.with(|hits| !hits.is_empty()) fallback=empty>
            <ul aria-label="Found messages" class="flex flex-col gap-px">
                <For
                    each=move || hits.get()
                    key=|id| *id
                    children=move |id| hit_row(store, id)
                />
            </ul>
        </Show>
    }
}

#[component]
pub fn Sidebar(store: Store) -> impl IntoView {
    let query = Signal::derive(move || store.with(|chat| chat.query.clone()));
    let press = move |event: ev::KeyboardEvent| {
        hold_typing(&event);
        if event.key() == "Escape" {
            act(store, |chat| chat.query = String::new());
        }
    };
    let is_searching = Memo::new(move |_| query.with(|query| !query.trim().is_empty()));
    let groups = move || {
        view! {
            <RoomGroup store=store title="Channels" is_direct=false />
            <RoomGroup store=store title="Direct messages" is_direct=true />
        }
    };
    view! {
        <div class="flex min-h-0 w-full flex-1 flex-col gap-4 p-3">
            <Profile store=store />
            <div role="search" class="relative">
                <SearchIcon class="text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" />
                <Input
                    attr:r#type="search"
                    attr:data-chat-search="true"
                    attr:aria-label="Search messages and people"
                    attr:placeholder="Search messages"
                    class="ps-8"
                    value=query
                    on_value_change=move |text: String| act(store, |chat| chat.query = text)
                    on:keydown=press
                />
            </div>
            <div class="-mx-1 flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-1">
                <Show when=move || is_searching.get() fallback=groups>
                    <Hits store=store />
                </Show>
            </div>
        </div>
    }
}

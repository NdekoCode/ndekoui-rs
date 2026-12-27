use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronLeftIcon, HashIcon};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::composer::Composer;
use super::data::PEOPLE;
use super::dom::{focus_later, reveal_later};
use super::message_row::MessageRow;
use super::model::{Place, Room};
use super::parts::{Face, TypingNote};
use super::store::{Store, act};

fn topic_of(room: &Room) -> &'static str {
    let Some(person) = room.person else {
        return room.topic;
    };
    PEOPLE[person].role
}

fn room_title(store: Store) -> Option<impl IntoView> {
    let room = store.with_untracked(|chat| chat.room().cloned())?;
    let topic = topic_of(&room);
    let mark = match room.person {
        Some(person) => view! { <Face store=store person=person class="size-7" /> }.into_any(),
        None => view! { <HashIcon class="text-muted-foreground size-4 shrink-0" /> }.into_any(),
    };
    Some(view! {
        {mark}
        <div class="min-w-0 flex-1">
            <h1 class="truncate text-sm font-semibold">{room.name}</h1>
            <p class="text-muted-foreground truncate text-xs">{topic}</p>
        </div>
    })
}

fn leave_room(store: Store) {
    act(store, |chat| chat.is_chatting = false);
    focus_later("[aria-label=\"Channels and people\"] [aria-current=\"page\"]");
}

#[component]
fn RoomHeader(store: Store, open: Memo<u32>) -> impl IntoView {
    let title = move || {
        let _ = open.get();
        room_title(store)
    };
    view! {
        <header class="flex h-14 shrink-0 items-center gap-2 px-3 @4xl:px-5">
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class="@4xl:hidden"
                attr:aria-label="Back to the channels"
                on_click=move |_: ev::MouseEvent| leave_room(store)
            >
                <ChevronLeftIcon />
            </Button>
            {title}
        </header>
    }
}

#[component]
fn NewDivider() -> impl IntoView {
    view! {
        <li class="flex items-center gap-3 px-3 pt-3">
            <span class="bg-primary/30 h-px flex-1"></span>
            <span class="text-primary-ink text-xs font-medium">"New since your last visit"</span>
            <span class="bg-primary/30 h-px flex-1"></span>
        </li>
    }
}

#[component]
pub fn Conversation(store: Store) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let open = Memo::new(move |_| store.with(|chat| chat.open));
    let ids = Memo::new(move |_| store.with(|chat| chat.room_messages()));
    let target = Memo::new(move |_| {
        store.with(|chat| {
            let last = chat.room_messages().last().copied();
            let found = chat.found.filter(|_| chat.thread.is_none());
            (chat.open, found.or(last))
        })
    });
    Effect::new(move |_| {
        let (_, message) = target.get();
        if let Some(id) = message {
            let selector = format!("[data-room-log] [data-message=\"{id}\"]");
            reveal_later(selector, should_reduce_motion.get_untracked());
        }
    });
    let label = Memo::new(move |_| store.with(|chat| chat.room_label(chat.open)));
    let placeholder = Signal::derive(move || format!("Message {}", label.get()));
    let row = move |id: u32| {
        let is_new = Memo::new(move |_| store.with(|chat| chat.new_from == Some(id)));
        let is_grouped = Memo::new(move |_| {
            let ids = ids.get();
            store.with(|chat| chat.follows_same_author(&ids, id))
        });
        view! {
            <Show when=move || is_new.get()>
                <NewDivider />
            </Show>
            <MessageRow store=store id=id is_grouped=is_grouped has_thread=true />
        }
    };
    view! {
        <RoomHeader store=store open=open />
        <div class="min-h-0 flex-1 overflow-y-auto">
            <div class="mx-auto flex min-h-full w-full max-w-3xl flex-col justify-end px-1 pt-6 pb-1 @4xl:px-3">
                <ol
                    data-room-log="true"
                    aria-label=move || format!("Messages in {}", label.get())
                    class="flex flex-col"
                >
                    <For each=move || ids.get() key=|id| *id children=row />
                </ol>
            </div>
        </div>
        <div class="mx-auto w-full max-w-3xl shrink-0 px-3 pb-3">
            <TypingNote store=store place=Place::Room />
            <Composer store=store place=Place::Room placeholder=placeholder />
        </div>
    }
}

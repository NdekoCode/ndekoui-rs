use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{LogInIcon, PhoneIcon, SendIcon, XIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::dom::focus_later;
use super::face::Face;
use super::model::{Office, Room, Talk, room_of};

pub fn close_room(office: RwSignal<Office>) {
    let selected = office.with_untracked(|office| office.selected);
    let Some(id) = selected else {
        return;
    };
    office.update(Office::close);
    let name = room_of(id).name;
    focus_later(format!("[data-room=\"{name}\"]"));
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Offer {
    Knocking,
    Enter,
    Full,
    Quiet,
    Calling,
    Join,
}

fn offer_of(office: &Office, room: &Room) -> Offer {
    let is_mine = office.my_room == room.id;
    let is_knocking = office.knock.is_some();
    if !is_mine && is_knocking {
        return Offer::Knocking;
    }
    if office.is_full(room) {
        return Offer::Full;
    }
    if !is_mine {
        return Offer::Enter;
    }
    if room.is_quiet() {
        return Offer::Quiet;
    }
    if office.call.is_some() {
        return Offer::Calling;
    }
    Offer::Join
}

#[component]
fn RoomAction(room: Room, office: RwSignal<Office>) -> impl IntoView {
    let offer = Memo::new(move |_| office.with(|office| offer_of(office, &room)));
    move || match offer.get() {
        Offer::Knocking => view! {
            <div class="flex items-center gap-2">
                <p class="min-w-0 flex-1 text-[13px]">"Waiting for an answer"</p>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=move |_| office.update(Office::stop_knocking)
                >
                    "Stop waiting"
                </Button>
            </div>
        }
        .into_any(),
        Offer::Full => view! {
            <Button disabled=true>
                <LogInIcon />
                "Room is full"
            </Button>
        }
        .into_any(),
        Offer::Enter => view! {
            <Button on_click=move |_| office.update(|office| office.enter(room.id))>
                <LogInIcon />
                "Go to "
                {room.name}
            </Button>
        }
        .into_any(),
        Offer::Quiet => view! {
            <p class="text-muted-foreground text-xs">
                "Calls are off in this room, messages still work."
            </p>
        }
        .into_any(),
        Offer::Calling => view! {
            <p class="text-primary-ink text-[13px] font-medium">"You are in the call"</p>
        }
        .into_any(),
        Offer::Join => view! {
            <Button on_click=move |_| office.update(Office::join_call)>
                <PhoneIcon />
                "Join the call"
            </Button>
        }
        .into_any(),
    }
}

#[component]
fn TalkLine(talk: Talk) -> impl IntoView {
    view! {
        <li class="flex flex-col transition-[opacity,translate] duration-200 starting:translate-y-1 starting:opacity-0 motion-reduce:transition-none">
            <span class="text-muted-foreground text-xs">{talk.who}</span>
            <span class="text-[13px] wrap-anywhere">{talk.text}</span>
        </li>
    }
}

#[component]
fn RoomTalk(room: Room, office: RwSignal<Office>) -> impl IntoView {
    let talks = Memo::new(move |_| office.with(|office| office.talks_in(room.id)));
    let is_silent = move || talks.with(Vec::is_empty);
    let is_mine = Memo::new(move |_| office.with(|office| office.my_room == room.id));
    let is_typing = Memo::new(move |_| {
        let has_typing = office.with(Office::has_company_typing);
        has_typing && is_mine.get()
    });
    let draft = Signal::derive(move || office.with(|office| office.draft.clone()));
    let is_blank = Signal::derive(move || draft.with(|draft| draft.trim().is_empty()));
    let send = move |event: ev::SubmitEvent| {
        event.prevent_default();
        office.update(Office::send);
    };
    view! {
        <section aria-label="Messages" class="flex min-h-0 flex-1 flex-col gap-3">
            <h3 class="text-muted-foreground text-xs font-medium">"Said in this room"</h3>
            <ul
                aria-live="polite"
                class="flex min-h-24 flex-1 flex-col gap-3 overflow-y-auto"
            >
                <Show when=is_silent>
                    <li class="text-muted-foreground text-[13px]">"Nothing yet today."</li>
                </Show>
                <For each=move || talks.get() key=|talk| talk.id let:talk>
                    <TalkLine talk=talk />
                </For>
                <Show when=move || is_typing.get()>
                    <li class="text-muted-foreground text-xs">"Someone is typing"</li>
                </Show>
            </ul>
            <Show when=move || is_mine.get()>
                <form
                    on:submit=send
                    on:keydown=move |event: ev::KeyboardEvent| event.stop_propagation()
                    class="flex gap-1.5"
                >
                    <Input
                        attr:aria-label="Write to the room"
                        attr:placeholder="Write to the room"
                        attr:autocomplete="off"
                        value=draft
                        on_value_change=move |text: String| {
                            office.update(|office| office.draft = text);
                        }
                    />
                    <Button
                        r#type="submit"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Icon
                        disabled=is_blank
                        attr:aria-label="Send"
                    >
                        <SendIcon />
                    </Button>
                </form>
            </Show>
        </section>
    }
}

#[component]
pub fn RoomPanel(room: Room, office: RwSignal<Office>) -> impl IntoView {
    let people = Memo::new(move |_| office.with(|office| office.people_in(room.id)));
    let has_people = move || people.with(|people| !people.is_empty());
    view! {
        <div class="flex h-full min-h-0 flex-col gap-4 p-4">
            <div class="flex items-start gap-2">
                <div class="min-w-0 flex-1">
                    <h2 class="truncate text-base font-semibold">{room.name}</h2>
                    <p class="text-muted-foreground text-xs">{room.hint}</p>
                </div>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Close the room details"
                    on_click=move |_| close_room(office)
                >
                    <XIcon />
                </Button>
            </div>
            <RoomAction room=room office=office />
            <Show when=has_people>
                <ul
                    aria-label="People in this room"
                    class="flex max-h-44 flex-col gap-2.5 overflow-y-auto"
                >
                    <For each=move || people.get() key=|person| person.id let:person>
                        <li class="flex items-center gap-2.5">
                            <Face name=person.name status=person.status />
                            <div class="min-w-0 flex-1">
                                <p class="truncate text-[13px] font-medium">{person.name}</p>
                                <p class="text-muted-foreground truncate text-xs">
                                    {person.status.label()} ", " {person.doing}
                                </p>
                            </div>
                        </li>
                    </For>
                </ul>
            </Show>
            <RoomTalk room=room office=office />
        </div>
    }
}

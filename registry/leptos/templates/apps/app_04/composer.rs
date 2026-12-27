use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowUpIcon, MicIcon, TrashIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::level_bars::LevelBars;

use super::dom::{focus_later, hold_typing};
use super::model::{Place, clock_of};
use super::store::{Store, act};

const BOX: &str = "bg-card hairline-ring ring-border has-[textarea:focus-visible]:ring-ring flex items-end gap-1 rounded-2xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-shadow duration-150";

const FIELD: &str = "col-start-1 row-start-1 max-h-40 min-w-0 px-2 py-1 text-[15px] leading-6 break-words whitespace-pre-wrap";

pub const ROOM_FIELD: &str = "[data-composer=\"room\"]";

pub const THREAD_FIELD: &str = "[data-composer=\"thread\"]";

fn field_label_of(place: Place) -> &'static str {
    match place {
        Place::Room => "Message",
        Place::Thread => "Reply in this thread",
    }
}

pub fn close_thread(store: Store) {
    act(store, |chat| chat.thread = None);
    focus_later(ROOM_FIELD);
}

fn start_voice(store: Store) {
    act(store, |chat| chat.start_voice());
    focus_later("[aria-label=\"Send this voice message\"]");
}

fn drop_voice(store: Store) {
    act(store, |chat| chat.recording = None);
    focus_later(ROOM_FIELD);
}

fn send_voice(store: Store) {
    act(store, |chat| chat.send_voice());
    focus_later(ROOM_FIELD);
}

fn mark_of(place: Place) -> &'static str {
    match place {
        Place::Room => "room",
        Place::Thread => "thread",
    }
}

#[component]
fn VoiceRecorder(store: Store) -> impl IntoView {
    let time = move || {
        let seconds = store.with(|chat| chat.recording);
        clock_of(seconds.unwrap_or(0.0))
    };
    view! {
        <div role="group" aria-label="Voice message" class=BOX>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Delete this voice message"
                on_click=move |_: ev::MouseEvent| drop_voice(store)
            >
                <TrashIcon />
            </Button>
            <div class="flex h-8 min-w-0 flex-1 items-center gap-3 px-1">
                <span
                    aria-hidden="true"
                    class="bg-destructive size-2 shrink-0 rounded-full"
                ></span>
                <span role="timer" class="w-9 text-[13px] tabular-nums">
                    {time}
                </span>
                <LevelBars is_active=true count=24 class="h-5 min-w-0 flex-1 overflow-hidden" />
            </div>
            <Button
                size=ButtonSize::IconSm
                attr:aria-label="Send this voice message"
                on_click=move |_: ev::MouseEvent| send_voice(store)
            >
                <ArrowUpIcon />
            </Button>
        </div>
    }
}

#[component]
fn WritingBox(
    store: Store,
    place: Place,
    #[prop(into)] placeholder: Signal<String>,
) -> impl IntoView {
    let draft = Memo::new(move |_| store.with(|chat| chat.draft(place)));
    let is_empty = Signal::derive(move || draft.with(|draft| draft.trim().is_empty()));
    let is_room = place == Place::Room;
    let send = move || {
        act(store, |chat| {
            chat.send(place);
        });
    };
    let press = move |event: ev::KeyboardEvent| {
        if !event.alt_key() {
            hold_typing(&event);
        }
        let is_writing = event.shift_key() || event.is_composing();
        let sends = event.key() == "Enter" && !is_writing;
        let closes = event.key() == "Escape" && place == Place::Thread;
        if closes {
            close_thread(store);
        }
        if sends {
            event.prevent_default();
            send();
        }
    };
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        send();
    };
    let write = move |event: ev::Event| {
        let text = event_target_value(&event);
        act(store, |chat| chat.write(place, text));
    };
    let voice_button = is_room.then(|| {
        view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Record a voice message"
                on_click=move |_: ev::MouseEvent| start_voice(store)
            >
                <MicIcon />
            </Button>
        }
    });
    view! {
        <form class=BOX on:submit=submit>
            <div class="grid min-w-0 flex-1 overflow-y-auto">
                <span aria-hidden="true" class=cn(&[FIELD, "invisible"])>
                    {move || draft.get()}
                    " "
                </span>
                <textarea
                    data-composer=mark_of(place)
                    rows="1"
                    aria-label=field_label_of(place)
                    placeholder=move || placeholder.get()
                    class=cn(
                        &[
                            FIELD,
                            "placeholder:text-muted-foreground h-full w-full resize-none bg-transparent outline-none",
                        ],
                    )
                    prop:value=move || draft.get()
                    on:input=write
                    on:keydown=press
                ></textarea>
            </div>
            {voice_button}
            <Button
                r#type="submit"
                size=ButtonSize::IconSm
                disabled=is_empty
                attr:aria-label="Send"
            >
                <ArrowUpIcon />
            </Button>
        </form>
    }
}

#[component]
pub fn Composer(
    store: Store,
    place: Place,
    #[prop(into)] placeholder: Signal<String>,
) -> impl IntoView {
    let is_recording = Memo::new(move |_| {
        let is_recording = store.with(|chat| chat.recording.is_some());
        is_recording && place == Place::Room
    });
    let writing = move || view! { <WritingBox store=store place=place placeholder=placeholder /> };
    view! {
        <Show when=move || is_recording.get() fallback=writing>
            <VoiceRecorder store=store />
        </Show>
    }
}

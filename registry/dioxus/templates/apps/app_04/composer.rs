use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowUpIcon, MicIcon, TrashIcon};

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
fn VoiceRecorder(store: Store, seconds: f64) -> Element {
    rsx! {
        div { role: "group", aria_label: "Voice message", class: BOX,
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Delete this voice message",
                onclick: move |_| drop_voice(store),
                TrashIcon {}
            }
            div { class: "flex h-8 min-w-0 flex-1 items-center gap-3 px-1",
                span { "aria-hidden": "true", class: "bg-destructive size-2 shrink-0 rounded-full" }
                span { role: "timer", class: "w-9 text-[13px] tabular-nums", {clock_of(seconds)} }
                LevelBars { is_active: true, count: 24, class: "h-5 min-w-0 flex-1 overflow-hidden" }
            }
            Button {
                size: ButtonSize::IconSm,
                aria_label: "Send this voice message",
                onclick: move |_| send_voice(store),
                ArrowUpIcon {}
            }
        }
    }
}

#[component]
pub fn Composer(store: Store, place: Place, placeholder: String) -> Element {
    let draft = store.read().draft(place);
    let recording = store.read().recording;
    let is_empty = draft.trim().is_empty();
    let is_room = place == Place::Room;
    let send = move || {
        act(store, |chat| {
            chat.send(place);
        });
    };
    let press = move |event: KeyboardEvent| {
        let modifiers = event.modifiers();
        if !modifiers.alt() {
            hold_typing(&event);
        }
        let is_writing = modifiers.shift() || event.is_composing();
        let sends = event.key() == Key::Enter && !is_writing;
        let closes = event.key() == Key::Escape && place == Place::Thread;
        if closes {
            close_thread(store);
        }
        if sends {
            event.prevent_default();
            send();
        }
    };
    if let Some(seconds) = recording.filter(|_| is_room) {
        return rsx! {
            VoiceRecorder { store, seconds }
        };
    }
    rsx! {
        form {
            class: BOX,
            onsubmit: move |event| {
                event.prevent_default();
                send();
            },
            div { class: "grid min-w-0 flex-1 overflow-y-auto",
                span { "aria-hidden": "true", class: cn(&[FIELD, "invisible"]), "{draft} " }
                textarea {
                    "data-composer": mark_of(place),
                    rows: "1",
                    aria_label: field_label_of(place),
                    placeholder,
                    class: cn(&[FIELD, "placeholder:text-muted-foreground h-full w-full resize-none bg-transparent outline-none"]),
                    value: "{draft}",
                    oninput: move |event| act(store, |chat| chat.write(place, event.value())),
                    onkeydown: press,
                }
            }
            if is_room {
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Record a voice message",
                    onclick: move |_| start_voice(store),
                    MicIcon {}
                }
            }
            Button {
                r#type: "submit",
                size: ButtonSize::IconSm,
                disabled: is_empty,
                aria_label: "Send",
                ArrowUpIcon {}
            }
        }
    }
}

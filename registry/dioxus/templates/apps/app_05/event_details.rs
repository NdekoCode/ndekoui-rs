use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ClockIcon, MapPinIcon, PencilIcon, TrashIcon, UsersIcon};
use ndekoui_dioxus::toast::{self, ToastAction, ToastOptions};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::popover::{PopoverContent, PopoverDescription, PopoverTitle};

use super::data::CALENDARS;
use super::dates::long_date_of;
use super::dom::{focus_later, hold_typing};
use super::model::{Event, time_span_of};
use super::store::{Store, act};

const FACT: &str = "text-muted-foreground flex items-start gap-2 text-[13px] [&>svg]:mt-0.5 [&>svg]:size-3.5 [&>svg]:shrink-0";

pub fn delete_event(store: Store, id: u32) {
    let mut deleted = None;
    act(store, |agenda| deleted = agenda.delete(id));
    let Some(event) = deleted else {
        return;
    };
    let restore = move |_: &MouseEvent| act(store, |agenda| agenda.restore(event.clone()));
    let options = ToastOptions::new().action(ToastAction::new("Undo", restore));
    toast::message("Event deleted", options);
}

#[component]
pub fn EventDetails(store: Store, event: Event) -> Element {
    let id = event.id;
    let calendar = CALENDARS[event.calendar];
    let guests = event.guests.join(", ");
    rsx! {
        PopoverContent { class: "w-72",
            div {
                class: "flex flex-col gap-3",
                onkeydown: move |event| hold_typing(&event),
                onpointerdown: move |event| event.stop_propagation(),
                div { class: "flex flex-col gap-1",
                    p { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                        span { class: "size-2 rounded-full", style: "background-color:{calendar.color}" }
                        "{calendar.name}"
                    }
                    PopoverTitle { class: "text-[15px] font-semibold text-balance break-words", "{event.title}" }
                    PopoverDescription { class: "text-[13px]", {long_date_of(event.day)} }
                }
                div { class: "flex flex-col gap-1.5",
                    p { class: FACT,
                        ClockIcon {}
                        span { class: "tabular-nums", {time_span_of(&event)} }
                    }
                    if !event.place.is_empty() {
                        p { class: FACT,
                            MapPinIcon {}
                            span { class: "min-w-0 break-words", "{event.place}" }
                        }
                    }
                    if !guests.is_empty() {
                        p { class: FACT,
                            UsersIcon {}
                            span { class: "min-w-0", "{guests}" }
                        }
                    }
                }
                div { class: "flex justify-end gap-1.5",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| delete_event(store, id),
                        TrashIcon {}
                        "Delete"
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| {
                            act(store, |agenda| agenda.edit(id));
                            focus_later("[data-event-title]");
                        },
                        PencilIcon {}
                        "Edit event"
                    }
                }
            }
        }
    }
}

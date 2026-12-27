use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ClockIcon, MapPinIcon, PencilIcon, TrashIcon, UsersIcon};
use ndekoui_leptos::toast::{self, ToastAction, ToastOptions};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::popover::{PopoverContent, PopoverDescription, PopoverTitle};

use super::data::CALENDARS;
use super::dates::long_date_of;
use super::dom::focus_later;
use super::model::{Event, time_span_of};
use super::store::{Store, act};

const FACT: &str = "text-muted-foreground flex items-start gap-2 text-[13px] [&>svg]:mt-0.5 [&>svg]:size-3.5 [&>svg]:shrink-0";

pub fn delete_event(store: Store, id: u32) {
    let mut deleted = None;
    act(store, |agenda| deleted = agenda.delete(id));
    let Some(event) = deleted else {
        return;
    };
    let restore = move |_: &ev::MouseEvent| act(store, |agenda| agenda.restore(event.clone()));
    let options = ToastOptions::new().action(ToastAction::new("Undo", restore));
    toast::message("Event deleted", options);
}

fn facts_of(event: &Event) -> impl IntoView + use<> {
    let span = time_span_of(event);
    let guests = event.guests.join(", ");
    let has_place = !event.place.is_empty();
    let has_guests = !guests.is_empty();
    let place = event.place.clone();
    let place = has_place.then(|| {
        view! {
            <p class=FACT>
                <MapPinIcon />
                <span class="min-w-0 break-words">{place}</span>
            </p>
        }
    });
    let guests = has_guests.then(|| {
        view! {
            <p class=FACT>
                <UsersIcon />
                <span class="min-w-0">{guests}</span>
            </p>
        }
    });
    view! {
        <div class="flex flex-col gap-1.5">
            <p class=FACT>
                <ClockIcon />
                <span class="tabular-nums">{span}</span>
            </p>
            {place}
            {guests}
        </div>
    }
}

fn details_of(store: Store, id: u32) -> Option<impl IntoView + use<>> {
    let event = store.with(|agenda| agenda.event(id).cloned())?;
    let calendar = CALENDARS[event.calendar];
    let facts = facts_of(&event);
    let edit = move |_: ev::MouseEvent| {
        act(store, |agenda| agenda.edit(id));
        focus_later("[data-event-title]");
    };
    Some(view! {
        <div class="flex flex-col gap-3">
            <div class="flex flex-col gap-1">
                <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
                    <span
                        class="size-2 rounded-full"
                        style=format!("background-color:{}", calendar.color)
                    ></span>
                    {calendar.name}
                </p>
                <PopoverTitle class="text-[15px] font-semibold text-balance break-words">
                    {event.title}
                </PopoverTitle>
                <PopoverDescription class="text-[13px]">
                    {long_date_of(event.day)}
                </PopoverDescription>
            </div>
            {facts}
            <div class="flex justify-end gap-1.5">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=move |_: ev::MouseEvent| delete_event(store, id)
                >
                    <TrashIcon />
                    "Delete"
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=edit>
                    <PencilIcon />
                    "Edit event"
                </Button>
            </div>
        </div>
    })
}

#[component]
pub fn EventDetails(store: Store, id: u32) -> impl IntoView {
    view! {
        <PopoverContent class="w-72">
            {move || details_of(store, id)}
        </PopoverContent>
    }
}

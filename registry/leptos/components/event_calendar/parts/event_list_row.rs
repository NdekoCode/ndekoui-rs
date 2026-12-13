//! One event in a list: its colour, when it runs that day, its title and its place.

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::calendar_time::{Moment, is_past};
use super::types::CalendarEvent;
use super::utils::{event_chip_style, flag_of, time_label_on_day};

const ROW: &str = concat!(
    "flex w-full cursor-pointer items-start gap-3 rounded-md px-2 py-2 text-left text-[13px] outline-none ",
    "transition-colors duration-150 hover:bg-foreground/[0.04] ",
    "focus-visible:ring-[3px] focus-visible:ring-ring/25 ",
    "data-past-event:opacity-60",
);

/// One event in a list: its colour, when it runs that day, its title and its place.
#[component]
pub fn EventListRow(
    event: CalendarEvent,
    /// The day the row is listed under, so a multi-day event says when it runs that day.
    day: Moment,
    #[prop(into)] on_click: Callback<ev::MouseEvent>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let classes = cn(&[ROW, &class]);
    let style = event_chip_style(event.color);
    let past = flag_of(is_past(event.end));
    let when = time_label_on_day(&event, day);
    let title = event.title.clone();
    let location = event.location.clone();
    let has_location = !location.is_empty();
    view! {
        <button
            type="button"
            class=classes
            style=style
            data-past-event=past
            on:click=move |click| on_click.run(click)
        >
            <span aria-hidden="true" class="mt-[5px] size-2 shrink-0 rounded-full bg-(--chip)"></span>
            <span class="text-muted-foreground w-20 shrink-0 tabular-nums @2xl:w-32">{when}</span>
            <span class="flex min-w-0 flex-1 flex-col gap-0.5">
                <span class="truncate font-medium">{title}</span>
                <Show when=move || has_location>
                    <span class="text-muted-foreground truncate text-xs">{location.clone()}</span>
                </Show>
            </span>
        </button>
    }
}

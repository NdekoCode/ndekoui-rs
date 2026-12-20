//! One event in a list: its colour, when it runs that day, its title and its place.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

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
    on_click: EventHandler<MouseEvent>,
    #[props(default)] class: String,
) -> Element {
    let classes = cn(&[ROW, &class]);
    let style = event_chip_style(event.color);
    let past = flag_of(is_past(event.end));
    let when = time_label_on_day(&event, day);
    let has_location = !event.location.is_empty();
    rsx! {
        button {
            r#type: "button",
            class: classes,
            style,
            "data-past-event": past,
            onclick: move |click| on_click.call(click),
            span {
                aria_hidden: "true",
                class: "mt-[5px] size-2 shrink-0 rounded-full bg-(--chip)",
            }
            span { class: "text-muted-foreground w-20 shrink-0 tabular-nums @2xl:w-32",
                "{when}"
            }
            span { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                span { class: "truncate font-medium", "{event.title}" }
                if has_location {
                    span { class: "text-muted-foreground truncate text-xs", "{event.location}" }
                }
            }
        }
    }
}

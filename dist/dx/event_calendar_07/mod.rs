use dioxus::prelude::*;
use ndekoui_dioxus::icons::PlusIcon;

use crate::components::button::{Button, ButtonVariant};

use self::parts::calendar_time::{Moment, now};
use self::parts::index::{
    CalendarEvent, DayEventsPanel, EventDialog, MiniMonth, default_start_of, use_event_editor,
    use_event_list,
};
use self::parts::sample_events::build_sample_events;

/// A small month with a dot on busy days beside the events of the picked
/// day, which change in place.
#[component]
pub fn EventCalendar07() -> Element {
    let list = use_event_list(build_sample_events);
    let mut selected_day = use_signal(now);
    let editor = use_event_editor(list);
    let create_on_selected_day = move |_: MouseEvent| {
        let start = default_start_of(selected_day());
        editor.open_new_event(start);
    };
    let pick_day = move |day: Moment| selected_day.set(day);
    let open_event = move |event: CalendarEvent| editor.open_event(event);
    let events = list.events;
    rsx! {
        div { class: "bg-card hairline-ring ring-border @container w-full max-w-3xl rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "flex flex-col gap-4 p-3 @xl:flex-row @xl:gap-6 @xl:p-4",
                div { class: "mx-auto flex w-fit shrink-0 flex-col gap-3 @xl:mx-0",
                    MiniMonth {
                        events: events(),
                        selected: selected_day(),
                        on_select: pick_day,
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        class: "w-full",
                        onclick: create_on_selected_day,
                        PlusIcon {}
                        "New event"
                    }
                }
                DayEventsPanel {
                    day: selected_day(),
                    events: events(),
                    on_event_select: open_event,
                    class: "min-w-0 flex-1 @xl:pt-1.5",
                }
            }
            EventDialog { editor }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

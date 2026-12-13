use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::PlusIcon;

use crate::components::ui::button::{Button, ButtonVariant};

use super::parts::calendar_time::{Moment, now};
use super::parts::index::{
    CalendarEvent, DayEventsPanel, EventDialog, MiniMonth, default_start_of, use_event_editor,
    use_event_list,
};
use super::parts::sample_events::build_sample_events;

/// A small month with a dot on busy days beside the events of the picked
/// day, which change in place.
#[component]
pub fn EventCalendar07() -> impl IntoView {
    let list = use_event_list(build_sample_events);
    let selected_day = RwSignal::new(now());
    let editor = use_event_editor(list);
    let create_on_selected_day = move |_: ev::MouseEvent| {
        let start = default_start_of(selected_day.get_untracked());
        editor.open_new_event(start);
    };
    let pick_day = move |day: Moment| selected_day.set(day);
    let open_event = move |event: CalendarEvent| editor.open_event(event);
    view! {
        <div class="bg-card hairline-ring ring-border @container w-full max-w-3xl rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <div class="flex flex-col gap-4 p-3 @xl:flex-row @xl:gap-6 @xl:p-4">
                <div class="mx-auto flex w-fit shrink-0 flex-col gap-3 @xl:mx-0">
                    <MiniMonth events=list.events selected=selected_day on_select=pick_day />
                    <Button variant=ButtonVariant::Outline class="w-full" on_click=create_on_selected_day>
                        <PlusIcon />
                        "New event"
                    </Button>
                </div>
                <DayEventsPanel
                    day=selected_day
                    events=list.events
                    on_event_select=open_event
                    class="min-w-0 flex-1 @xl:pt-1.5"
                />
            </div>
            <EventDialog editor=editor />
        </div>
    }
}

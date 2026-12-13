//! The events of one day as a list, with a heading that names the day and counts them.

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::PlusIcon;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::calendar_time::{Moment, is_today, weekday_month_day};
use super::event_list_row::EventListRow;
use super::types::CalendarEvent;
use super::utils::{agenda_events_for_day, default_start_of, event_count_label_of};

/// An empty day, which offers to plan an event when it can.
#[component]
fn EmptyDay(
    #[prop(into)] day: Signal<Moment>,
    on_event_create: Option<Callback<Moment>>,
) -> impl IntoView {
    let can_create = on_event_create.is_some();
    let create_event = move |_: ev::MouseEvent| {
        let start = default_start_of(day.get_untracked());
        if let Some(on_event_create) = on_event_create {
            on_event_create.run(start);
        }
    };
    view! {
        <div class="hairline-border border-border flex flex-wrap items-center justify-between gap-3 rounded-lg border-dashed px-3 py-3">
            <p class="text-muted-foreground text-[13px]">"No events on this day"</p>
            <Show when=move || can_create>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=create_event>
                    <PlusIcon />
                    "New event"
                </Button>
            </Show>
        </div>
    }
}

/// The events of one day as a list, with a heading that names the day and counts them.
#[component]
pub fn DayEventsPanel(
    #[prop(into)] day: Signal<Moment>,
    #[prop(into)] events: Signal<Vec<CalendarEvent>>,
    #[prop(into)] on_event_select: Callback<CalendarEvent>,
    /// Offers to plan an event when the day is empty.
    #[prop(optional)]
    on_event_create: Option<Callback<Moment>>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let day_events = Memo::new(move |_| {
        let day = day.get();
        events.with(|events| agenda_events_for_day(events, day))
    });
    let has_events = move || !day_events.with(|events| events.is_empty());
    let day_label = move || weekday_month_day(day.get());
    let is_today_day = move || is_today(day.get());
    let count_label = move || event_count_label_of(day_events.with(|events| events.len()));
    let classes = cn(&["flex min-w-0 flex-col gap-2", &class]);
    let rows = move || {
        let listed_day = day.get();
        day_events
            .get()
            .into_iter()
            .map(|event| {
                let picked = event.clone();
                let select = move |_: ev::MouseEvent| on_event_select.run(picked.clone());
                view! {
                    <li>
                        <EventListRow event=event day=listed_day on_click=select />
                    </li>
                }
            })
            .collect_view()
    };
    view! {
        <section aria-label=day_label class=classes>
            <header aria-live="polite" class="flex items-baseline justify-between gap-3 px-2">
                <h3 class="flex min-w-0 items-baseline gap-2 text-sm font-medium">
                    <span class="truncate">{day_label}</span>
                    <Show when=is_today_day>
                        <span class="text-primary-ink shrink-0 text-xs font-normal">"Today"</span>
                    </Show>
                </h3>
                <p class="text-muted-foreground shrink-0 text-xs tabular-nums">{count_label}</p>
            </header>
            <AnimatedSize>
                <Show when=has_events>
                    <ul class="flex flex-col">{rows}</ul>
                </Show>
                <Show when=move || !has_events()>
                    <EmptyDay day=day on_event_create=on_event_create />
                </Show>
            </AnimatedSize>
        </section>
    }
    .into_any()
}

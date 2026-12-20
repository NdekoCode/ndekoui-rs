use leptos::prelude::*;

use super::data::WorkEvent;
use super::work_glyphs::EventGlyph;
use super::work_model::{EventDay, actor_name_of, clock_of, event_days_of};

/// A change: its glyph, who made it, what it did and when.
fn event_row_of(event: WorkEvent) -> impl IntoView + use<> {
    let name = actor_name_of(event.actor_id);
    let clock = clock_of(event.at);
    view! {
        <li class="flex gap-3 py-1.5">
            <EventGlyph kind=event.kind />
            <p class="text-muted-foreground min-w-0 flex-1 pt-0.5 text-[13px] leading-5">
                <span class="text-foreground font-medium">{name}</span>
                " "
                {event.text}
                <time datetime=event.at class="ms-2 text-xs tabular-nums">
                    {clock}
                </time>
            </p>
        </li>
    }
}

/// The changes of one day, under its label.
fn day_section_of(day: EventDay) -> impl IntoView + use<> {
    let label = day.label;
    let section_label = label.clone();
    let rows = day.events.into_iter().map(event_row_of);
    let drawn = rows.collect_view();
    view! {
        <section aria-label=section_label>
            <h4 class="text-muted-foreground pb-1 text-xs font-medium">{label}</h4>
            <ul>{drawn}</ul>
        </section>
    }
}

/// What happened on the task, by day, the newest first. The days are drawn
/// anew from the events, so a sub-task checked again shows its last word.
#[component]
pub fn ActivityPanel(#[prop(into)] events: Signal<Vec<WorkEvent>>) -> impl IntoView {
    let days = move || {
        let grouped = events.with(|all| event_days_of(all));
        let sections = grouped.into_iter().map(day_section_of);
        sections.collect_view()
    };
    view! { <div class="flex flex-col gap-2">{days}</div> }
}

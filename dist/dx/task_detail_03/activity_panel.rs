use dioxus::prelude::*;

use super::data::WorkEvent;
use super::work_glyphs::EventGlyph;
use super::work_model::{actor_name_of, clock_of, event_days_of};

/// A change: its glyph, who made it, what it did and when.
#[component]
fn EventRow(event: WorkEvent) -> Element {
    let name = actor_name_of(event.actor_id);
    let clock = clock_of(event.at);
    rsx! {
        li { class: "flex gap-3 py-1.5",
            EventGlyph { kind: event.kind }
            p { class: "text-muted-foreground min-w-0 flex-1 pt-0.5 text-[13px] leading-5",
                span { class: "text-foreground font-medium", "{name}" }
                " "
                "{event.text}"
                time {
                    datetime: "{event.at}",
                    class: "ms-2 text-xs tabular-nums",
                    "{clock}"
                }
            }
        }
    }
}

/// What happened on the task, by day, the newest first.
#[component]
pub fn ActivityPanel(events: Vec<WorkEvent>) -> Element {
    let days = event_days_of(&events);
    rsx! {
        div { class: "flex flex-col gap-2",
            for day in days {
                section { key: "{day.key}", aria_label: "{day.label}",
                    h4 { class: "text-muted-foreground pb-1 text-xs font-medium", "{day.label}" }
                    ul {
                        for event in day.events {
                            EventRow { key: "{event.id}", event }
                        }
                    }
                }
            }
        }
    }
}

use dioxus::prelude::*;

use crate::components::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

use self::parts::activity_model::{
    ActivityEvent, EventBody, TASK_HISTORY, TASK_KEY, change_of, kind_of,
};
use self::parts::event_parts::{ActorName, ChangeDetail, EventGlyph, sentence_of};
use self::parts::motion_parts::Swap;
use self::parts::time::{count_label, exact_time_of, relative_time_of};

const TIME_BUTTON: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 shrink-0 cursor-pointer rounded-sm text-xs whitespace-nowrap tabular-nums transition-colors outline-none focus-visible:ring-[3px]";

fn is_history_event(event: &ActivityEvent) -> bool {
    let is_comment = matches!(event.body, EventBody::Comment(_));
    !is_comment
}

fn history_events() -> Vec<ActivityEvent> {
    let mut events = TASK_HISTORY.to_vec();
    events.retain(is_history_event);
    events
}

fn time_label_of(at: &str, is_exact: bool) -> String {
    if is_exact {
        return exact_time_of(at);
    }
    relative_time_of(at)
}

fn time_aria_label_of(label: &str) -> String {
    format!("{label}. Switch between the exact and the relative time")
}

/// The time of an event, relative until a click shows the exact one.
#[component]
fn EventTime(at: &'static str) -> Element {
    let mut is_exact = use_signal(|| false);
    let exact = is_exact();
    let label = time_label_of(at, exact);
    let aria_label = time_aria_label_of(&label);
    rsx! {
        button {
            r#type: "button",
            aria_pressed: exact.to_string(),
            aria_label,
            onclick: move |_| is_exact.set(!exact),
            class: TIME_BUTTON,
            AnimatedSize { r#as: AnimatedSizeAs::Span, axis: SizeAxis::Width,
                Swap { swap_key: label.clone(),
                    time { datetime: at, "{label}" }
                }
            }
        }
    }
}

#[component]
fn HistoryEntry(event: ActivityEvent) -> Element {
    let detail = change_of(&event);
    rsx! {
        li { class: "flex gap-3 py-2",
            EventGlyph { kind: kind_of(&event) }
            div { class: "min-w-0 flex-1 pt-0.5",
                div { class: "flex items-start justify-between gap-3",
                    p { class: "text-muted-foreground min-w-0 text-[13px] leading-5",
                        ActorName { actor_id: event.actor_id }
                        " "
                        {sentence_of(&event)}
                    }
                    EventTime { at: event.at }
                }
                if let Some(change) = detail {
                    ChangeDetail { change, class: "mt-1" }
                }
            }
        }
    }
}

/// The history of a task: every change with who made it, the value before
/// and after, and a time that switches between relative and exact.
#[component]
pub fn Activity01() -> Element {
    let events = history_events();
    let count = count_label(events.len(), "change", "changes");
    rsx! {
        section { aria_label: "Task history", class: "w-full max-w-md",
            header { class: "flex items-baseline justify-between gap-3",
                h3 { class: "text-sm font-medium", "History" }
                p { class: "text-muted-foreground text-xs",
                    span { class: "tabular-nums", "{TASK_KEY}" }
                    " · {count}"
                }
            }
            ol { class: "mt-2",
                for event in events {
                    HistoryEntry { key: "{event.id}", event }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

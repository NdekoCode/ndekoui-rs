use dioxus::prelude::*;
use ndekoui_dioxus::icons::ChevronRightIcon;
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use self::parts::activity_model::{
    ActivityEvent, EventBody, TASK_HISTORY, change_of, comment_of, newest_first,
};
use self::parts::event_parts::{ChangeDetail, sentence_of};
use self::parts::glyphs::PersonAvatar;
use self::parts::motion_parts::height_presence_of;
use self::parts::people::{is_current_user, person_of};
use self::parts::time::{exact_time_of, relative_time_of};

const SHOWN_COUNT: usize = 6;

const ROW_BUTTON: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex h-8 w-full cursor-pointer items-center gap-2 rounded-lg px-1.5 text-left outline-none focus-visible:ring-[3px] disabled:cursor-default disabled:hover:bg-transparent";

const CHEVRON: &str = "text-muted-foreground size-3 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

fn short_name_of(actor_id: &str) -> &'static str {
    if is_current_user(actor_id) {
        return "You";
    }
    person_of(actor_id).first_name
}

fn recent_events() -> Vec<ActivityEvent> {
    let mut newest = newest_first(&TASK_HISTORY);
    newest.truncate(SHOWN_COUNT);
    newest
}

fn toggled_open(current: Option<&'static str>, event_id: &'static str) -> Option<&'static str> {
    let is_open = current == Some(event_id);
    if is_open {
        return None;
    }
    Some(event_id)
}

fn row_class_of(is_open: bool) -> String {
    if is_open {
        return cn(&["rounded-lg", "bg-foreground/[0.03]"]);
    }
    cn(&["rounded-lg"])
}

fn chevron_class_of(is_open: bool) -> String {
    if is_open {
        return cn(&[CHEVRON, "rotate-90"]);
    }
    cn(&[CHEVRON])
}

#[component]
fn EventDetail(event: ActivityEvent) -> Element {
    let detail = change_of(&event);
    let comment = comment_of(&event);
    rsx! {
        div { class: "flex flex-col gap-1.5 ps-7 pe-2 pb-2.5",
            if let Some(change) = detail {
                ChangeDetail { change }
            }
            if let Some(body) = comment {
                p { class: "text-[13px] leading-5", "{body}" }
            }
            time {
                datetime: event.at,
                class: "text-muted-foreground text-xs tabular-nums",
                {exact_time_of(event.at)}
            }
        }
    }
}

/// One line per event; a click opens its detail under it.
#[component]
fn CompactRow(event: ActivityEvent, open_id: Signal<Option<&'static str>>) -> Element {
    let mut open_id = open_id;
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = height_presence_of(should_reduce_motion());
    let detail_id = use_id();
    let is_created = matches!(event.body, EventBody::Created);
    let is_expandable = !is_created;
    let is_open = open_id() == Some(event.id);
    let detail = use_presence(is_open, motion);
    let toggle = move |_| {
        let next = toggled_open(*open_id.peek(), event.id);
        open_id.set(next);
    };
    rsx! {
        li { class: row_class_of(is_open),
            button {
                r#type: "button",
                aria_expanded: is_open.to_string(),
                aria_controls: "{detail_id}",
                disabled: is_created,
                onclick: toggle,
                class: ROW_BUTTON,
                PersonAvatar {
                    person: person_of(event.actor_id),
                    class: "size-4 text-[8px]",
                }
                span { class: "text-muted-foreground min-w-0 flex-1 truncate text-xs",
                    span { class: "text-foreground font-medium", {short_name_of(event.actor_id)} }
                    " "
                    {sentence_of(&event)}
                }
                time {
                    datetime: event.at,
                    class: "text-muted-foreground shrink-0 text-[11px] tabular-nums",
                    {relative_time_of(event.at)}
                }
                if is_expandable {
                    ChevronRightIcon { class: chevron_class_of(is_open) }
                }
            }
            div { id: "{detail_id}",
                if detail.is_mounted() {
                    div {
                        class: "overflow-hidden",
                        style: detail.style(),
                        "data-ndekoui-presence": detail.mark(),
                        onmounted: move |mounted| detail.on_mounted(mounted),
                        EventDetail { event }
                    }
                }
            }
        }
    }
}

/// The latest events of a task in one compact line each, for a side panel;
/// a line opens to show the change and its exact time.
#[component]
pub fn Activity03() -> Element {
    let open_id = use_signal(|| None::<&'static str>);
    let events = recent_events();
    rsx! {
        section { aria_label: "Recent activity", class: "w-full max-w-72",
            h3 { class: "text-muted-foreground px-1.5 text-xs font-medium", "Recent activity" }
            ul { class: "mt-1.5 flex flex-col gap-0.5",
                for event in events {
                    CompactRow { key: "{event.id}", event, open_id }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{AudioLinesIcon, MicIcon, SearchIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::Button;
use crate::components::ui::input::Input;

use super::dom::{focus_later, hold_typing};
use super::model::{Meeting, Phase, clock_of};
use super::store::{Store, act};

const ROW: &str = "flex w-full min-w-0 cursor-pointer flex-col gap-0.5 rounded-lg px-2.5 py-2 text-start outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/25";

fn row_tone_of(is_open: bool) -> &'static str {
    if is_open {
        return "bg-foreground/[0.07]";
    }
    "hover:bg-foreground/[0.04]"
}

fn status_of(meeting: &Meeting) -> String {
    if !meeting.is_finished {
        return "Not finished".to_string();
    }
    let left = meeting.open_actions();
    if left == 0 {
        return "All done".to_string();
    }
    let actions = count_of(left, "action", None);
    format!("{actions} left")
}

fn show_meeting(store: Store, id: u32) {
    act(store, |recorder| recorder.show(id));
    focus_later("[data-sheet-open=\"meetings\"]");
}

fn start_recording(store: Store) {
    act(store, |recorder| recorder.start());
    focus_later("[aria-label=\"Mark this moment\"]");
}

#[component]
fn MeetingRow(store: Store, meeting: Meeting) -> Element {
    let id = meeting.id;
    let is_open = store.read().open == id;
    rsx! {
        li {
            button {
                r#type: "button",
                "aria-current": is_open.then_some("page"),
                class: cn(&[ROW, row_tone_of(is_open)]),
                onclick: move |_| show_meeting(store, id),
                span { class: "flex min-w-0 items-center gap-2",
                    span { class: "min-w-0 flex-1 truncate text-[13px] font-medium", "{meeting.title}" }
                    if !meeting.is_finished {
                        span { "aria-hidden": "true", class: "bg-destructive size-1.5 shrink-0 rounded-full" }
                    }
                }
                span { class: "text-muted-foreground flex min-w-0 items-center justify-between gap-2 text-xs tabular-nums",
                    span { class: "truncate", "{meeting.when}, {clock_of(meeting.heard)}" }
                    span { class: "shrink-0", {status_of(&meeting)} }
                }
            }
        }
    }
}

#[component]
pub fn Meetings(store: Store) -> Element {
    let recorder = store.read();
    let query = recorder.query.clone();
    let listed: Vec<Meeting> = recorder
        .listed()
        .iter()
        .filter_map(|id| recorder.meeting_of(*id).cloned())
        .collect();
    let is_busy = recorder.phase != Phase::Idle;
    let press = move |event: KeyboardEvent| {
        hold_typing(&event);
        if event.key() == Key::Escape {
            act(store, |recorder| recorder.query = String::new());
        }
    };
    rsx! {
        div { class: "flex min-h-0 w-full flex-1 flex-col gap-3",
            div { class: "flex h-8 shrink-0 items-center gap-2 px-2",
                AudioLinesIcon { class: "text-primary-ink size-4.5" }
                span { class: "text-sm font-semibold", "Earshot" }
            }
            Button {
                class: "w-full",
                disabled: is_busy,
                onclick: move |_| start_recording(store),
                MicIcon {}
                "Record a meeting"
            }
            if is_busy {
                p { class: "text-muted-foreground px-2 text-xs", "Finish the current recording to start another." }
            }
            div { role: "search", class: "relative",
                SearchIcon { class: "text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" }
                Input {
                    r#type: "search",
                    aria_label: "Search meetings",
                    placeholder: "Search meetings",
                    class: "ps-8",
                    value: query,
                    on_value_change: move |text: String| act(store, |recorder| recorder.query = text),
                    onkeydown: press,
                }
            }
            nav { aria_label: "Meetings", class: "min-h-0 flex-1 overflow-y-auto",
                if listed.is_empty() {
                    p { class: "text-muted-foreground px-2 py-6 text-center text-[13px]", "No meeting has this name." }
                }
                ul { class: "flex flex-col gap-px",
                    for meeting in listed {
                        MeetingRow { key: "{meeting.id}", store, meeting }
                    }
                }
            }
        }
    }
}

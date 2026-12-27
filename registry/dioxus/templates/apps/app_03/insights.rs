use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ClockIcon, ListChecksIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::skeleton::Skeleton;

use super::data::{Point, SPEAKERS};
use super::model::{Action, Phase, clock_of};
use super::store::{Store, act};

const POINT: &str = "group/point flex w-full cursor-pointer flex-col gap-1 rounded-lg px-2.5 py-2 text-start outline-none transition-colors duration-150 hover:bg-foreground/[0.04] focus-visible:ring-[3px] focus-visible:ring-ring/25";

fn action_tone_of(is_done: bool) -> &'static str {
    if is_done {
        return "text-muted-foreground line-through decoration-foreground/30";
    }
    "text-foreground"
}

#[component]
fn PointRow(store: Store, point: Point) -> Element {
    rsx! {
        li {
            button {
                r#type: "button",
                class: POINT,
                onclick: move |_| act(store, |recorder| recorder.focus_moment(point.at)),
                span { class: "text-[13px] leading-5 text-pretty", "{point.text}" }
                span { class: "text-muted-foreground group-hover/point:text-primary-ink inline-flex items-center gap-1 text-xs tabular-nums transition-colors duration-150",
                    ClockIcon { class: "size-3" }
                    "Said at {clock_of(f64::from(point.at))}"
                }
            }
        }
    }
}

#[component]
fn ActionRow(store: Store, action: Action) -> Element {
    let owner = SPEAKERS[action.owner].name;
    rsx! {
        li { class: "flex items-start gap-2.5 px-2.5 py-2",
            span { class: "flex h-5 items-center",
                Checkbox {
                    checked: action.is_done,
                    aria_label: action.text,
                    on_checked_change: move |_: bool| act(store, |recorder| recorder.toggle_action(action.id)),
                }
            }
            div { class: "min-w-0 flex-1",
                p { class: cn(&["text-[13px] leading-5 text-pretty transition-colors duration-150", action_tone_of(action.is_done)]),
                    "{action.text}"
                }
                p { class: "text-muted-foreground flex items-center gap-1.5 pt-1 text-xs",
                    Avatar { seed: owner, class: "size-4" }
                    span { class: "truncate", "{owner}" }
                }
            }
        }
    }
}

#[component]
fn Waiting(is_writing: bool) -> Element {
    if is_writing {
        return rsx! {
            div { "aria-hidden": "true", class: "flex flex-col gap-3 px-2.5 py-2",
                Skeleton { class: "h-3.5 w-full" }
                Skeleton { class: "h-3.5 w-4/5" }
                Skeleton { class: "h-3.5 w-11/12" }
                Skeleton { class: "h-3.5 w-3/5" }
            }
        };
    }
    rsx! {
        div { class: "flex flex-col items-center gap-1 px-6 py-14 text-center",
            span { class: "keycap-3d text-muted-foreground mb-2 grid size-9 place-items-center rounded-lg",
                ListChecksIcon { class: "size-4" }
            }
            p { class: "text-sm font-medium", "The summary comes at the end" }
            p { class: "text-muted-foreground text-[13px] text-balance",
                "Finish the recording to get the main points and who does what."
            }
        }
    }
}

#[component]
pub fn Insights(store: Store) -> Element {
    let recorder = store.read();
    let Some(meeting) = recorder.meeting() else {
        return rsx! {};
    };
    let is_writing = recorder.phase == Phase::Writing && recorder.is_live_open();
    let points = meeting.points();
    let left = count_of(meeting.open_actions(), "action", None);
    if !meeting.is_finished {
        return rsx! {
            Waiting { is_writing }
        };
    }
    if points.is_empty() {
        return rsx! {
            p { class: "text-muted-foreground px-2.5 py-14 text-center text-[13px] text-balance",
                "This recording was too short to summarize."
            }
        };
    }
    rsx! {
        div { class: "flex flex-col gap-5 pb-36 transition-opacity duration-200 starting:opacity-0 @4xl:pb-6",
            section { class: "flex flex-col gap-1",
                h2 { class: "px-2.5 text-[13px] font-semibold", "Main points" }
                ul { class: "flex flex-col gap-px",
                    for point in points {
                        PointRow { key: "{point.at}", store, point }
                    }
                }
            }
            section { class: "flex flex-col gap-1",
                div { class: "flex items-baseline justify-between px-2.5",
                    h2 { class: "text-[13px] font-semibold", "Who does what" }
                    p { class: "text-muted-foreground text-xs tabular-nums", "{left} left" }
                }
                ul { class: "bg-card hairline-ring ring-border flex flex-col rounded-xl py-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                    for action in meeting.actions.iter().copied() {
                        ActionRow { key: "{action.id}", store, action }
                    }
                }
            }
        }
    }
}

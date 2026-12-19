use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    CircleDashedIcon, ClockIcon, ListTreeIcon, MessageCircleIcon, PlusIcon, UserIcon,
};
use ndekoui_dioxus::progress::number_text;

use crate::components::ui::avatar::Avatar;

use super::data::{Person, StatusId, WorkEventKind};
use super::work_model::segments_of;

const PIE_RADIUS: f64 = 2.0;

const PIE_CIRCUMFERENCE: f64 = 2.0 * std::f64::consts::PI * PIE_RADIUS;

const RING_RADIUS: f64 = 6.5;

const RING_LENGTH: f64 = 2.0 * std::f64::consts::PI * RING_RADIUS;

const RING_ARC: &str =
    "stroke-primary transition-[stroke-dashoffset,stroke] duration-300 ease-(--ease-out-strong)";

const STRIKE_TITLE: &str = "relative min-w-0 truncate text-[13px] transition-colors duration-200";

const STRIKE_LINE: &str = "bg-foreground/35 pointer-events-none absolute inset-x-0 top-1/2 h-px origin-left scale-x-0 transition-transform duration-200 ease-(--ease-out-strong)";

const GLYPH_FRAME: &str = "keycap-3d text-muted-foreground relative flex size-6 shrink-0 items-center justify-center rounded-full [&_svg]:size-3";

const MENTION_CHIP: &str =
    "bg-primary/10 text-primary-ink dark:bg-primary/20 rounded-[4px] px-0.5 font-medium";

const COMMENT_TEXT: &str = "text-[13px] leading-5 [overflow-wrap:anywhere] whitespace-pre-wrap";

fn status_color_of(status: StatusId) -> &'static str {
    match status {
        StatusId::Backlog => "var(--muted-foreground)",
        StatusId::Todo => "var(--muted-foreground)",
        StatusId::InProgress => "var(--warning)",
        StatusId::InReview => "var(--primary)",
        StatusId::Done => "var(--success)",
    }
}

pub fn status_name_of(status: StatusId) -> &'static str {
    match status {
        StatusId::Backlog => "Backlog",
        StatusId::Todo => "Todo",
        StatusId::InProgress => "In progress",
        StatusId::InReview => "In review",
        StatusId::Done => "Done",
    }
}

fn pie_dash_of(share: f64) -> String {
    let filled = share * PIE_CIRCUMFERENCE;
    let filled_text = number_text(filled);
    let circumference_text = number_text(PIE_CIRCUMFERENCE);
    format!("{filled_text} {circumference_text}")
}

/// A ring with a pie that fills as the work moves on.
#[component]
fn StartedShape(share: f64) -> Element {
    rsx! {
        circle {
            "cx": "7",
            "cy": "7",
            "r": "6",
            "stroke": "currentColor",
            "stroke-width": "1.5",
        }
        circle {
            "cx": "7",
            "cy": "7",
            "r": "2",
            "stroke": "currentColor",
            "stroke-width": "4",
            "stroke-dasharray": pie_dash_of(share),
            "transform": "rotate(-90 7 7)",
        }
    }
}

fn status_shape_of(status: StatusId) -> Element {
    match status {
        StatusId::Backlog => rsx! {
            circle {
                "cx": "7",
                "cy": "7",
                "r": "6",
                "stroke": "currentColor",
                "stroke-width": "1.5",
                "stroke-dasharray": "1.6 1.9",
            }
        },
        StatusId::Todo => rsx! {
            circle {
                "cx": "7",
                "cy": "7",
                "r": "6",
                "stroke": "currentColor",
                "stroke-width": "1.5",
            }
        },
        StatusId::InProgress => rsx! {
            StartedShape { share: 0.5 }
        },
        StatusId::InReview => rsx! {
            StartedShape { share: 0.75 }
        },
        StatusId::Done => rsx! {
            circle {
                "cx": "7",
                "cy": "7",
                "r": "7",
                "fill": "currentColor",
            }
            path {
                "d": "M4.4 7.2 6.2 9l3.4-3.8",
                "stroke": "var(--card)",
                "stroke-width": "1.6",
                "stroke-linecap": "round",
                "stroke-linejoin": "round",
            }
        },
    }
}

fn glyph_style_of(status: StatusId) -> String {
    let color = status_color_of(status);
    format!("color:{color}")
}

/// The shape and color of a status.
#[component]
pub fn StatusGlyph(status: StatusId) -> Element {
    rsx! {
        svg {
            "viewBox": "0 0 14 14",
            "fill": "none",
            "aria-hidden": "true",
            style: glyph_style_of(status),
            class: "size-3.5 shrink-0",
            {status_shape_of(status)}
        }
    }
}

/// A person's face.
#[component]
pub fn PersonAvatar(person: Person, class: &'static str) -> Element {
    let classes = cn(&["size-6 text-[10px]", class]);
    rsx! {
        Avatar { class: classes, seed: person.name }
    }
}

/// The faces of the people on the task, ringed in the page's color.
#[component]
pub fn PeopleStack(people: Vec<Person>) -> Element {
    rsx! {
        span { class: "flex items-center -space-x-1.5",
            for person in people {
                PersonAvatar {
                    key: "{person.id}",
                    person,
                    class: "size-5 text-[9px] ring-2 ring-background",
                }
            }
        }
    }
}

fn share_of(done: usize, total: usize) -> f64 {
    if total == 0 {
        return 0.0;
    }
    done as f64 / total as f64
}

fn is_complete_of(done: usize, total: usize) -> bool {
    let has_subtasks = total > 0;
    has_subtasks && done == total
}

fn dash_offset_of(done: usize, total: usize) -> String {
    let share = share_of(done, total);
    let offset = RING_LENGTH * (1.0 - share);
    number_text(offset)
}

fn ring_class_of(done: usize, total: usize) -> String {
    let is_complete = is_complete_of(done, total);
    if is_complete {
        return cn(&[RING_ARC, "stroke-success"]);
    }
    cn(&[RING_ARC])
}

/// The share of sub-tasks done, as an arc that travels round a ring.
#[component]
pub fn ProgressRing(done: usize, total: usize) -> Element {
    rsx! {
        svg {
            "viewBox": "0 0 16 16",
            "aria-hidden": "true",
            class: "size-4 -rotate-90",
            circle {
                "cx": "8",
                "cy": "8",
                "r": number_text(RING_RADIUS),
                "fill": "none",
                "stroke-width": "2",
                class: "stroke-foreground/10",
            }
            circle {
                "cx": "8",
                "cy": "8",
                "r": number_text(RING_RADIUS),
                "fill": "none",
                "stroke-width": "2",
                "stroke-linecap": "round",
                "stroke-dasharray": number_text(RING_LENGTH),
                "stroke-dashoffset": dash_offset_of(done, total),
                class: ring_class_of(done, total),
            }
        }
    }
}

fn title_class_of(is_done: bool, class: &str) -> String {
    if is_done {
        return cn(&[STRIKE_TITLE, "text-muted-foreground", class]);
    }
    cn(&[STRIKE_TITLE, class])
}

fn line_class_of(is_done: bool) -> String {
    if is_done {
        return cn(&[STRIKE_LINE, "scale-x-100"]);
    }
    cn(&[STRIKE_LINE])
}

/// A title struck from left to right when its sub-task is done.
#[component]
pub fn StrikeTitle(title: String, is_done: bool, class: &'static str) -> Element {
    rsx! {
        span { class: title_class_of(is_done, class),
            "{title}"
            span { aria_hidden: "true", class: line_class_of(is_done) }
        }
    }
}

fn event_icon_of(kind: WorkEventKind) -> Element {
    match kind {
        WorkEventKind::Created => rsx! {
            PlusIcon {}
        },
        WorkEventKind::Status => rsx! {
            CircleDashedIcon {}
        },
        WorkEventKind::Assignee => rsx! {
            UserIcon {}
        },
        WorkEventKind::Estimate => rsx! {
            ClockIcon {}
        },
        WorkEventKind::Subtask => rsx! {
            ListTreeIcon {}
        },
        WorkEventKind::Comment => rsx! {
            MessageCircleIcon {}
        },
    }
}

/// The kind of a change on a small key cap.
#[component]
pub fn EventGlyph(kind: WorkEventKind, class: &'static str) -> Element {
    let classes = cn(&[GLYPH_FRAME, class]);
    rsx! {
        span { class: classes, {event_icon_of(kind)} }
    }
}

/// A comment's words, with each mention of a known person drawn as a
/// tinted chip.
#[component]
pub fn CommentText(body: String) -> Element {
    let segments = segments_of(&body);
    rsx! {
        p { class: COMMENT_TEXT,
            for (index, segment) in segments.into_iter().enumerate() {
                if segment.is_mention {
                    span { key: "{index}-{segment.text}", class: MENTION_CHIP, "{segment.text}" }
                } else {
                    span { key: "{index}-{segment.text}", "{segment.text}" }
                }
            }
        }
    }
}

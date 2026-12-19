use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BookmarkIcon, CheckIcon, CircleAlertIcon, ZapIcon};
use ndekoui_dioxus::progress::number_text;

use crate::components::ui::avatar::Avatar;

use super::data::{IssueTypeId, Person, PriorityId, StatusId};
use super::detail_model::{issue_type_of, status_of};

const PIE_RADIUS: f64 = 2.0;

const PIE_CIRCUMFERENCE: f64 = 2.0 * std::f64::consts::PI * PIE_RADIUS;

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
    let color = status_of(status).color;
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

/// One bar of the priority glyph: where it stands and how tall it is.
struct PriorityBar {
    x: f64,
    height: f64,
}

const PRIORITY_BARS: [PriorityBar; 3] = [
    PriorityBar {
        x: 1.5,
        height: 4.0,
    },
    PriorityBar {
        x: 5.75,
        height: 7.0,
    },
    PriorityBar {
        x: 10.0,
        height: 10.0,
    },
];

fn filled_bar_count_of(priority: PriorityId) -> usize {
    match priority {
        PriorityId::Urgent => 3,
        PriorityId::High => 3,
        PriorityId::Medium => 2,
        PriorityId::Low => 1,
        PriorityId::None => 0,
    }
}

fn bar_opacity_of(index: usize, filled_count: usize) -> &'static str {
    if index < filled_count {
        return "0.75";
    }
    "0.2"
}

fn bar_top_of(bar: &PriorityBar) -> String {
    let top = 12.0 - bar.height;
    number_text(top)
}

fn priority_shape_of(priority: PriorityId) -> Element {
    if priority == PriorityId::Urgent {
        return rsx! {
            g { style: "color:var(--destructive)",
                rect {
                    "x": "1",
                    "y": "1",
                    "width": "12",
                    "height": "12",
                    "rx": "3.5",
                    "fill": "currentColor",
                    "fill-opacity": "0.16",
                }
                rect {
                    "x": "6.25",
                    "y": "3.5",
                    "width": "1.5",
                    "height": "4.75",
                    "rx": "0.75",
                    "fill": "currentColor",
                }
                circle {
                    "cx": "7",
                    "cy": "10.1",
                    "r": "0.95",
                    "fill": "currentColor",
                }
            }
        };
    }
    if priority == PriorityId::None {
        return rsx! {
            g { "fill": "currentColor", "fill-opacity": "0.45",
                for bar in PRIORITY_BARS.iter() {
                    rect {
                        key: "{bar.x}",
                        "x": number_text(bar.x),
                        "y": "6.25",
                        "width": "2.5",
                        "height": "1.5",
                        "rx": "0.75",
                    }
                }
            }
        };
    }
    let filled_count = filled_bar_count_of(priority);
    rsx! {
        g { "fill": "currentColor",
            for (index, bar) in PRIORITY_BARS.iter().enumerate() {
                rect {
                    key: "{bar.x}",
                    "x": number_text(bar.x),
                    "y": bar_top_of(bar),
                    "width": "2.5",
                    "height": number_text(bar.height),
                    "rx": "0.75",
                    "fill-opacity": bar_opacity_of(index, filled_count),
                }
            }
        }
    }
}

/// The bars of a priority, or the urgent mark.
#[component]
pub fn PriorityGlyph(priority: PriorityId, #[props(default)] class: &'static str) -> Element {
    let classes = cn(&["text-foreground size-3.5 shrink-0", class]);
    rsx! {
        svg { "viewBox": "0 0 14 14", "aria-hidden": "true", class: classes,
            {priority_shape_of(priority)}
        }
    }
}

fn type_glyph_of(kind: IssueTypeId) -> Element {
    match kind {
        IssueTypeId::Task => rsx! {
            CheckIcon { stroke_width: 2.5, class: "size-2.5" }
        },
        IssueTypeId::Bug => rsx! {
            CircleAlertIcon { stroke_width: 2.5, class: "size-2.5" }
        },
        IssueTypeId::Story => rsx! {
            BookmarkIcon { stroke_width: 2.5, class: "size-2.5" }
        },
        IssueTypeId::Epic => rsx! {
            ZapIcon { stroke_width: 2.5, class: "size-2.5" }
        },
    }
}

/// The small colored plate that tells a task's type.
#[component]
pub fn IssueTypeGem(kind: IssueTypeId) -> Element {
    let meta = issue_type_of(kind);
    let gem_style = format!("--gem:{}", meta.color);
    rsx! {
        span {
            role: "img",
            aria_label: meta.name,
            style: gem_style,
            class: "gem-plate inline-flex size-4 shrink-0 items-center justify-center rounded-[5px]",
            {type_glyph_of(kind)}
        }
    }
}

/// A person's face.
#[component]
pub fn PersonAvatar(person: Person, #[props(default)] class: &'static str) -> Element {
    let classes = cn(&["size-5 text-[9px]", class]);
    rsx! {
        Avatar { class: classes, seed: person.name }
    }
}

const MAX_STACKED_PEOPLE: usize = 3;

const HIDDEN_PEOPLE: &str = "bg-muted text-muted-foreground relative inline-flex size-5 items-center justify-center rounded-full text-[10px] font-medium tabular-nums ring-2 ring-card";

/// Up to three faces, then the count of the others, ringed in the card's
/// color.
#[component]
pub fn PeopleStack(people: Vec<Person>) -> Element {
    let shown_count = people.len().min(MAX_STACKED_PEOPLE);
    let hidden_count = people.len() - shown_count;
    let has_hidden = hidden_count > 0;
    let shown = people.into_iter().take(MAX_STACKED_PEOPLE);
    rsx! {
        span { class: "flex items-center -space-x-1.5",
            for person in shown {
                PersonAvatar {
                    key: "{person.id}",
                    person,
                    class: "ring-2 ring-card",
                }
            }
            if has_hidden {
                span { class: HIDDEN_PEOPLE, "+{hidden_count}" }
            }
        }
    }
}

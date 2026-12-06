use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::progress::number_text;

use crate::components::ui::avatar::Avatar;

use super::people::Person;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusId {
    Backlog,
    Todo,
    InProgress,
    InReview,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PriorityId {
    Urgent,
    High,
    Medium,
    Low,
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

fn status_color_of(status: StatusId) -> &'static str {
    match status {
        StatusId::Backlog => "var(--muted-foreground)",
        StatusId::Todo => "var(--muted-foreground)",
        StatusId::InProgress => "var(--warning)",
        StatusId::InReview => "var(--primary)",
        StatusId::Done => "var(--success)",
    }
}

pub fn priority_name_of(priority: PriorityId) -> &'static str {
    match priority {
        PriorityId::Urgent => "Urgent",
        PriorityId::High => "High",
        PriorityId::Medium => "Medium",
        PriorityId::Low => "Low",
    }
}

const PIE_RADIUS: f64 = 2.0;

const PIE_CIRCUMFERENCE: f64 = 2.0 * std::f64::consts::PI * PIE_RADIUS;

fn pie_dasharray_of(share: f64) -> String {
    let filled = share * PIE_CIRCUMFERENCE;
    let filled_text = number_text(filled);
    let circumference_text = number_text(PIE_CIRCUMFERENCE);
    format!("{filled_text} {circumference_text}")
}

fn glyph_style_of(status: StatusId) -> String {
    let color = status_color_of(status);
    format!("color:{color}")
}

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
            "stroke-dasharray": pie_dasharray_of(share),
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

const BAR_HEIGHTS: [f64; 3] = [4.0, 7.0, 10.0];

const PRIORITY: &str = "text-foreground size-3.5 shrink-0";

fn filled_bars_of(priority: PriorityId) -> usize {
    match priority {
        PriorityId::Urgent => 3,
        PriorityId::High => 3,
        PriorityId::Medium => 2,
        PriorityId::Low => 1,
    }
}

fn bar_opacity_of(index: usize, filled_count: usize) -> &'static str {
    if index < filled_count {
        return "0.8";
    }
    "0.2"
}

fn bar_x_of(index: usize) -> String {
    let offset = index as f64 * 4.25;
    number_text(1.5 + offset)
}

fn bar_y_of(height: f64) -> String {
    number_text(12.0 - height)
}

fn priority_class_of(priority: PriorityId, class: &str) -> String {
    let is_urgent = priority == PriorityId::Urgent;
    if is_urgent {
        return cn(&[PRIORITY, "text-destructive-ink", class]);
    }
    cn(&[PRIORITY, class])
}

#[component]
pub fn PriorityGlyph(priority: PriorityId, #[props(default)] class: &'static str) -> Element {
    let filled_count = filled_bars_of(priority);
    let heights = BAR_HEIGHTS.iter().enumerate();
    rsx! {
        svg {
            "viewBox": "0 0 14 14",
            "aria-hidden": "true",
            class: priority_class_of(priority, class),
            for (index, height) in heights {
                rect {
                    key: "{height}",
                    "x": bar_x_of(index),
                    "y": bar_y_of(*height),
                    "width": "2.5",
                    "height": number_text(*height),
                    "rx": "0.75",
                    "fill": "currentColor",
                    "fill-opacity": bar_opacity_of(index, filled_count),
                }
            }
        }
    }
}

#[component]
pub fn PersonAvatar(person: Person, #[props(default)] class: &'static str) -> Element {
    let classes = cn(&["size-6 text-[10px]", class]);
    rsx! {
        Avatar { class: classes, seed: person.name }
    }
}

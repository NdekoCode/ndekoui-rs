use std::rc::Rc;

use dioxus::html::ScrollBehavior;
use dioxus::html::geometry::PixelsVector2D;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowDownIcon, ArrowUpIcon};

use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::input::Input;

use self::parts::cells::{GRID_CARD, HINT, TOOLBAR};
use self::parts::orders::grouped_digits;

const TOTAL: usize = 10_000;

const ROW_HEIGHT: f64 = 36.0;

const VIEW_HEIGHT: f64 = 360.0;

const SPARE_ROWS: usize = 6;

const GRID: &str =
    "grid grid-cols-[4.5rem_minmax(8rem,1fr)_7rem_6rem_5.5rem] items-center gap-3 px-3 min-w-xl";

const LINE: &str = "hairline-b border-border hover:bg-foreground/[0.025] absolute inset-x-0 text-[13px] transition-colors duration-150 data-marked:bg-primary/[0.08]";

const PLACES: [&str; 5] = [
    "Harbor Row",
    "Mill Bridge",
    "Pinecrest",
    "Saltmarsh",
    "Windmill Yard",
];

const KINDS: [&str; 4] = ["Received", "Moved", "Counted", "Sent"];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Movement {
    number: usize,
    place: &'static str,
    kind: usize,
    units: usize,
    minutes: usize,
}

fn movement_at(index: usize) -> Movement {
    let mixed = index * 7919 + 104_729;
    Movement {
        number: index + 1,
        place: PLACES[mixed % PLACES.len()],
        kind: mixed / 11 % KINDS.len(),
        units: mixed / 13 % 240 + 1,
        minutes: mixed / 17 % 1440,
    }
}

fn kind_variant_of(kind: usize) -> BadgeVariant {
    match kind {
        0 => BadgeVariant::Success,
        1 => BadgeVariant::Info,
        2 => BadgeVariant::Secondary,
        _ => BadgeVariant::Outline,
    }
}

fn clock_of(minutes: usize) -> String {
    let hours = minutes / 60;
    let rest = minutes % 60;
    format!("{hours:02}:{rest:02}")
}

fn first_row_at(scroll_top: f64) -> usize {
    let row = (scroll_top / ROW_HEIGHT).floor().max(0.0) as usize;
    row.min(TOTAL - 1)
}

fn rows_in_view() -> usize {
    (VIEW_HEIGHT / ROW_HEIGHT).ceil() as usize
}

fn window_of(first: usize) -> std::ops::Range<usize> {
    let start = first.saturating_sub(SPARE_ROWS);
    let end = first + rows_in_view() + SPARE_ROWS;
    start..end.min(TOTAL)
}

fn place_text_of(first: usize) -> String {
    let last = first + rows_in_view();
    let from = grouped_digits(first as u32 + 1);
    let to = grouped_digits(last.min(TOTAL) as u32);
    let total = grouped_digits(TOTAL as u32);
    format!("{from} to {to} of {total}")
}

fn drawn_text_of(first: usize) -> String {
    let count = window_of(first).len();
    format!("{count} rows in the page")
}

fn row_style_of(index: usize) -> String {
    let top = index as f64 * ROW_HEIGHT;
    format!("top:{top}px;height:{ROW_HEIGHT}px")
}

fn body_style() -> String {
    let height = TOTAL as f64 * ROW_HEIGHT;
    format!("height:{height}px")
}

fn top_of(index: usize) -> f64 {
    index as f64 * ROW_HEIGHT
}

fn wanted_row_of(text: &str) -> Option<usize> {
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    let number = digits.parse::<usize>().ok()?;
    let is_known = (1..=TOTAL).contains(&number);
    is_known.then(|| number - 1)
}

fn is_wrong_row(text: &str) -> bool {
    let is_empty = text.trim().is_empty();
    !is_empty && wanted_row_of(text).is_none()
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

fn row_view(index: usize, marked: Option<usize>) -> Element {
    let movement = movement_at(index);
    rsx! {
        div {
            key: "{index}",
            role: "row",
            aria_rowindex: "{index + 2}",
            "data-marked": present_if(marked == Some(index)),
            style: row_style_of(index),
            class: cn(&[GRID, LINE]),
            span { role: "cell", class: "text-muted-foreground tabular-nums", {grouped_digits(movement.number as u32)} }
            span { role: "cell", class: "truncate font-medium", "{movement.place}" }
            span { role: "cell",
                Badge { variant: kind_variant_of(movement.kind), {KINDS[movement.kind]} }
            }
            span { role: "cell", class: "text-right tabular-nums", "{movement.units}" }
            span { role: "cell", class: "text-muted-foreground text-right tabular-nums", {clock_of(movement.minutes)} }
        }
    }
}

#[component]
pub fn DataGrid08() -> Element {
    let mut first = use_signal(|| 0_usize);
    let mut wanted = use_signal(String::new);
    let mut marked = use_signal(|| None::<usize>);
    let mut frame = use_signal(|| None::<Rc<MountedData>>);
    let go_to = move |index: usize| {
        let mounted = frame.peek().clone();
        spawn(async move {
            if let Some(mounted) = mounted {
                let target = PixelsVector2D::new(0.0, top_of(index));
                let _ = mounted.scroll(target, ScrollBehavior::Instant).await;
            }
        });
    };
    let follow_scroll = move |event: ScrollEvent| {
        let next = first_row_at(event.scroll_top());
        if next != *first.peek() {
            first.set(next);
        }
    };
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let Some(index) = wanted_row_of(&wanted.peek()) else {
            return;
        };
        marked.set(Some(index));
        go_to(index);
    };
    let is_wrong = is_wrong_row(&wanted.read());
    rsx! {
        section { aria_label: "Stock movements", class: cn(&[GRID_CARD, "max-w-3xl"]),
            div { class: TOOLBAR,
                h3 { class: "text-sm font-medium", "Movements" }
                p { class: cn(&[HINT, "tabular-nums"]), {place_text_of(first())} }
                form { class: "ml-auto flex items-center gap-1", novalidate: true, onsubmit: submit,
                    Input {
                        class: "h-7 w-28 text-xs md:text-xs",
                        inputmode: "numeric",
                        placeholder: "Go to row",
                        aria_label: "Row number, from 1 to 10,000",
                        aria_invalid: "{is_wrong}",
                        value: wanted(),
                        on_value_change: move |next| wanted.set(next),
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: "First row",
                        onclick: move |_| go_to(0),
                        ArrowUpIcon {}
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: "Last row",
                        onclick: move |_| go_to(TOTAL - 1),
                        ArrowDownIcon {}
                    }
                }
            }
            div {
                role: "table",
                aria_label: "Movements",
                aria_rowcount: "{TOTAL + 1}",
                tabindex: "0",
                style: "height:{VIEW_HEIGHT + ROW_HEIGHT}px",
                class: "hairline-t border-border focus-visible:inset-ring-ring/40 relative overflow-auto overscroll-contain outline-none focus-visible:inset-ring-2",
                onmounted: move |event: MountedEvent| frame.set(Some(event.data())),
                onscroll: follow_scroll,
                div {
                    role: "row",
                    style: "height:{ROW_HEIGHT}px",
                    class: cn(&[GRID, "bg-card hairline-b border-border text-muted-foreground sticky top-0 z-10 text-xs font-medium"]),
                    span { role: "columnheader", "Row" }
                    span { role: "columnheader", "Depot" }
                    span { role: "columnheader", "Kind" }
                    span { role: "columnheader", class: "text-right", "Units" }
                    span { role: "columnheader", class: "text-right", "Time" }
                }
                div { role: "rowgroup", class: "relative min-w-xl", style: body_style(),
                    {window_of(first()).map(|index| row_view(index, marked()))}
                }
            }
            p { class: cn(&[HINT, "hairline-t border-border px-3 py-2 tabular-nums"]), {drawn_text_of(first())} }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

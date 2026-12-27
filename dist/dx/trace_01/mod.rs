use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronRightIcon, CircleAlertIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::badge::{Badge, BadgeVariant};
use crate::components::page_moves::focus_on;

use self::parts::looks::{BAR, CARD, FACT_NAME, FACT_VALUE, ms_text_of, present_if};

struct Span {
    name: &'static str,
    service: usize,
    depth: usize,
    start: u32,
    length: u32,
    has_failed: bool,
    note: &'static str,
}

const SERVICES: [&str; 4] = ["Shop", "Stock", "Payment", "Mail"];

const SPANS: [Span; 10] = [
    Span {
        name: "Place the order",
        service: 0,
        depth: 0,
        start: 0,
        length: 1480,
        has_failed: false,
        note: "The whole request, from the button to the receipt.",
    },
    Span {
        name: "Check the basket",
        service: 0,
        depth: 1,
        start: 20,
        length: 90,
        has_failed: false,
        note: "Three lines, all of them for sale today.",
    },
    Span {
        name: "Reserve the loaves",
        service: 1,
        depth: 1,
        start: 120,
        length: 410,
        has_failed: false,
        note: "Forty rye loaves held for ten minutes.",
    },
    Span {
        name: "Read the shelf",
        service: 1,
        depth: 2,
        start: 130,
        length: 120,
        has_failed: false,
        note: "One row read from the stock table.",
    },
    Span {
        name: "Lock the row",
        service: 1,
        depth: 2,
        start: 260,
        length: 250,
        has_failed: false,
        note: "Waited 210 ms behind another order.",
    },
    Span {
        name: "Take the payment",
        service: 2,
        depth: 1,
        start: 540,
        length: 780,
        has_failed: false,
        note: "Two attempts, the second one went through.",
    },
    Span {
        name: "First attempt",
        service: 2,
        depth: 2,
        start: 550,
        length: 300,
        has_failed: true,
        note: "The bank did not answer within 300 ms.",
    },
    Span {
        name: "Second attempt",
        service: 2,
        depth: 2,
        start: 870,
        length: 430,
        has_failed: false,
        note: "Accepted after 430 ms.",
    },
    Span {
        name: "Send the receipt",
        service: 3,
        depth: 1,
        start: 1330,
        length: 130,
        has_failed: false,
        note: "Queued, the customer does not wait for it.",
    },
    Span {
        name: "Draw the letter",
        service: 3,
        depth: 2,
        start: 1340,
        length: 80,
        has_failed: false,
        note: "One template, no picture.",
    },
];

const TOTAL_MS: u32 = 1500;

const MARKS: [u32; 4] = [0, 500, 1000, 1500];

const ROW: &str = "group/row hover:bg-foreground/[0.03] focus-visible:inset-ring-ring/40 data-lit:bg-foreground/[0.05] grid h-9 cursor-pointer grid-cols-[minmax(9rem,2fr)_3fr] items-center gap-3 px-3 outline-none transition-colors duration-150 focus-visible:inset-ring-2";

const FOLD: &str = "text-muted-foreground flex size-5 shrink-0 cursor-pointer items-center justify-center rounded-sm [&_svg]:size-3.5 [&_svg]:transition-transform [&_svg]:duration-150";

const BLOCK: &str = "absolute inset-y-0 my-auto h-3 min-w-1 rounded-xs";

fn has_inside(index: usize) -> bool {
    let next = SPANS.get(index + 1);
    next.is_some_and(|next| next.depth > SPANS[index].depth)
}

fn parent_of(index: usize) -> Option<usize> {
    let depth = SPANS[index].depth;
    let before = &SPANS[..index];
    before.iter().rposition(|span| span.depth < depth)
}

fn indent_style_of(index: usize) -> String {
    let indent = SPANS[index].depth * 16;
    format!("padding-left:{indent}px")
}

fn block_style_of(index: usize) -> String {
    let span = &SPANS[index];
    let left = f64::from(span.start) * 100.0 / f64::from(TOTAL_MS);
    let width = f64::from(span.length) * 100.0 / f64::from(TOTAL_MS);
    let series = span.service + 1;
    format!("left:{left:.2}%;width:{width:.2}%;background:var(--series-{series})")
}

fn mark_style_of(mark: u32) -> String {
    let left = f64::from(mark) * 100.0 / f64::from(TOTAL_MS);
    format!("left:{left:.2}%")
}

fn dot_style_of(service: usize) -> String {
    let series = service + 1;
    format!("background:var(--series-{series})")
}

fn own_time_of(index: usize) -> u32 {
    let inside = (index + 1)..SPANS.len();
    let children = inside.filter(|child| parent_of(*child) == Some(index));
    let spent: u32 = children.map(|child| SPANS[child].length).sum();
    SPANS[index].length.saturating_sub(spent)
}

fn row_id_of(base: &str, index: usize) -> String {
    format!("{base}-{index}")
}

#[derive(Clone, Debug, PartialEq)]
struct Folds {
    closed: Vec<usize>,
    lit: usize,
}

impl Folds {
    fn is_open(&self, index: usize) -> bool {
        !self.closed.contains(&index)
    }

    fn is_shown(&self, index: usize) -> bool {
        let mut parent = parent_of(index);
        while let Some(current) = parent {
            if !self.is_open(current) {
                return false;
            }
            parent = parent_of(current);
        }
        true
    }

    fn rows(&self) -> Vec<usize> {
        let indexes = 0..SPANS.len();
        indexes.filter(|index| self.is_shown(*index)).collect()
    }

    fn toggle(&mut self, index: usize) {
        if !self.is_open(index) {
            self.closed.retain(|kept| *kept != index);
            return;
        }
        self.closed.push(index);
        if !self.is_shown(self.lit) {
            self.lit = index;
        }
    }

    fn press(&mut self, key: &str) -> bool {
        let rows = self.rows();
        let place = rows.iter().position(|row| *row == self.lit).unwrap_or(0);
        let is_folder = has_inside(self.lit);
        let is_open = self.is_open(self.lit);
        match key {
            "ArrowDown" => self.lit = rows[(place + 1).min(rows.len() - 1)],
            "ArrowUp" => self.lit = rows[place.saturating_sub(1)],
            "ArrowRight" if is_folder && !is_open => self.toggle(self.lit),
            "ArrowRight" if is_folder => self.lit = rows[place + 1],
            "ArrowLeft" if is_folder && is_open => self.toggle(self.lit),
            "ArrowLeft" => self.lit = parent_of(self.lit).unwrap_or(self.lit),
            "Home" => self.lit = rows[0],
            "End" => self.lit = rows[rows.len() - 1],
            _ => return false,
        }
        true
    }
}

fn tab_stop_of(is_stop: bool) -> &'static str {
    if is_stop {
        return "0";
    }
    "-1"
}

fn expanded_of(view: &Folds, index: usize) -> Option<String> {
    has_inside(index).then(|| view.is_open(index).to_string())
}

#[component]
fn SpanRow(index: usize, base: Signal<String>, mut view: Signal<Folds>) -> Element {
    let toggle = move |event: MouseEvent| {
        event.stop_propagation();
        view.write().toggle(index);
    };
    rsx! {
        div {
            role: "treeitem",
            id: row_id_of(&base.peek(), index),
            tabindex: tab_stop_of(view.read().lit == index),
            aria_level: (SPANS[index].depth + 1).to_string(),
            aria_expanded: expanded_of(&view.read(), index),
            aria_selected: (view.read().lit == index).to_string(),
            "data-lit": present_if(view.read().lit == index),
            class: ROW,
            onclick: move |_| view.write().lit = index,
            div { class: "flex min-w-0 items-center gap-1", style: indent_style_of(index),
                if has_inside(index) {
                    span { aria_hidden: "true", class: FOLD, onclick: toggle,
                        ChevronRightIcon { class: "in-aria-expanded:rotate-90" }
                    }
                } else {
                    span { class: "size-5 shrink-0" }
                }
                span { class: "truncate text-[13px]", {SPANS[index].name} }
                if SPANS[index].has_failed {
                    CircleAlertIcon { class: "text-destructive-ink size-3.5 shrink-0" }
                }
            }
            div { class: "flex items-center gap-2",
                div { class: "relative h-full min-h-9 flex-1",
                    span { class: BLOCK, style: block_style_of(index) }
                }
                span { class: "text-muted-foreground w-14 shrink-0 text-right text-xs tabular-nums",
                    {ms_text_of(SPANS[index].length)}
                }
            }
        }
    }
}

#[component]
pub fn Trace01() -> Element {
    let first = Folds {
        closed: vec![8],
        lit: 5,
    };
    let mut view = use_signal(|| first);
    let id = use_id();
    let base = use_signal(|| id);
    let press_key = move |event: KeyboardEvent| {
        let is_handled = view.write().press(&event.key().to_string());
        if is_handled {
            event.prevent_default();
            focus_on(&row_id_of(&base.peek(), view.peek().lit));
        }
    };
    rsx! {
        section { aria_label: "One order, step by step", class: cn(&[CARD, "max-w-4xl"]),
            header { class: BAR,
                h3 { class: "text-sm font-medium", "POST /orders" }
                Badge { variant: BadgeVariant::Success, "201" }
                p { class: "text-muted-foreground text-xs tabular-nums", "1.48 s, illustrative" }
                ul { aria_label: "Services", class: "ml-auto flex flex-wrap gap-3",
                    for service in 0..SERVICES.len() {
                        li {
                            key: "{service}",
                            class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                            span { class: "size-2 rounded-full", style: dot_style_of(service) }
                            {SERVICES[service]}
                        }
                    }
                }
            }
            div {
                aria_hidden: "true",
                class: "text-muted-foreground grid h-7 grid-cols-[minmax(9rem,2fr)_3fr] items-center gap-3 px-3 text-[11px] tabular-nums",
                span {}
                div { class: "relative mr-16 h-4",
                    for mark in MARKS {
                        span {
                            key: "{mark}",
                            class: "absolute -translate-x-1/2 whitespace-nowrap first:translate-x-0 last:-translate-x-full max-sm:not-first:not-last:hidden",
                            style: mark_style_of(mark),
                            {ms_text_of(mark)}
                        }
                    }
                }
            }
            div { role: "tree", aria_label: "Spans", onkeydown: press_key,
                for index in view.read().rows() {
                    SpanRow { key: "{index}", index, base, view }
                }
            }
            for index in [view.read().lit] {
                div {
                    key: "{index}",
                    class: "hairline-t border-border flex flex-col gap-3 p-4 transition-opacity duration-150 starting:opacity-0",
                    aria_live: "polite",
                    div { class: "flex items-center gap-2",
                        span {
                            class: "size-2 rounded-full",
                            style: dot_style_of(SPANS[index].service),
                        }
                        h4 { class: "text-[13px] font-medium", {SPANS[index].name} }
                        if SPANS[index].has_failed {
                            Badge { variant: BadgeVariant::Destructive, "Failed" }
                        }
                    }
                    p { class: "text-muted-foreground text-[13px]", {SPANS[index].note} }
                    dl { class: "grid grid-cols-3 gap-3",
                        div {
                            dt { class: FACT_NAME, "Starts at" }
                            dd { class: FACT_VALUE, {ms_text_of(SPANS[index].start)} }
                        }
                        div {
                            dt { class: FACT_NAME, "Takes" }
                            dd { class: FACT_VALUE, {ms_text_of(SPANS[index].length)} }
                        }
                        div {
                            dt { class: FACT_NAME, "Of its own" }
                            dd { class: FACT_VALUE, {ms_text_of(own_time_of(index))} }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

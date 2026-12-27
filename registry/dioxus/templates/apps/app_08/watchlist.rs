use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::input::Input;

use super::dom::focus_later;
use super::looks::{PANEL_TITLE, move_look_of};
use super::model::{Desk, WatchRow};

const OPEN_ROW: &str = "[aria-label='Symbols, arrow keys move between them'] [aria-pressed='true']";

const ROW: &str = "flex w-full cursor-pointer items-center justify-between gap-2 rounded-md px-2 py-1.5 text-start text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/25";

fn row_look_of(is_open: bool) -> &'static str {
    if is_open {
        return "bg-foreground/[0.07]";
    }
    "hover:bg-foreground/[0.03]"
}

fn step_of(key: &str) -> i64 {
    match key {
        "ArrowDown" => 1,
        "ArrowUp" => -1,
        _ => 0,
    }
}

#[component]
fn WatchButton(row: WatchRow, on_open: EventHandler<usize>) -> Element {
    let index = row.index;
    rsx! {
        button {
            r#type: "button",
            "aria-pressed": "{row.is_open}",
            onclick: move |_| on_open.call(index),
            class: cn(&[ROW, row_look_of(row.is_open)]),
            span { class: "flex min-w-0 flex-col leading-tight",
                span { class: "font-medium", "{row.listing.symbol}" }
                span { class: "text-muted-foreground truncate text-xs", "{row.listing.name}" }
            }
            span { class: "flex flex-col text-end leading-tight",
                span { class: "tabular-nums", "{row.price}" }
                span { class: cn(&["text-xs", move_look_of(row.is_up)]), "{row.change}" }
            }
        }
    }
}

#[component]
pub fn Watchlist(desk: Signal<Desk>) -> Element {
    let mut desk = desk;
    let rows = desk.read().watch_rows();
    let is_empty = rows.is_empty();
    let query = desk.read().query.clone();
    let walk = move |event: KeyboardEvent| {
        let step = step_of(&event.key().to_string());
        if step == 0 {
            return;
        }
        event.prevent_default();
        desk.write().step_listing(step);
        focus_later(OPEN_ROW);
    };
    rsx! {
        h2 { class: PANEL_TITLE, "Watchlist" }
        div { class: "px-2 pb-2",
            Input {
                r#type: "search",
                aria_label: "Search the watchlist",
                placeholder: "Symbol or company",
                value: query,
                on_value_change: move |text: String| desk.write().query = text,
            }
        }
        div {
            role: "group",
            "aria-label": "Symbols, arrow keys move between them",
            onkeydown: walk,
            class: "flex min-h-0 flex-1 flex-col gap-px overflow-y-auto px-1 pb-1",
            for row in rows {
                WatchButton {
                    key: "{row.index}",
                    row,
                    on_open: move |index: usize| desk.write().open_listing(index),
                }
            }
            if is_empty {
                p { class: "text-muted-foreground px-2 py-6 text-center text-xs", "No symbol matches this search." }
            }
        }
    }
}

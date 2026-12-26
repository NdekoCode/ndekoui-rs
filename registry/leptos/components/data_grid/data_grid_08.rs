use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowDownIcon, ArrowUpIcon};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::parts::cells::{GRID_CARD, HINT, TOOLBAR};
use super::parts::orders::grouped_digits;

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

fn row_view(index: usize, marked: RwSignal<Option<usize>>) -> impl IntoView {
    let movement = movement_at(index);
    view! {
        <div
            role="row"
            aria-rowindex=(index + 2).to_string()
            data-marked=move || present_if(marked.get() == Some(index))
            style=row_style_of(index)
            class=cn(&[GRID, LINE])
        >
            <span role="cell" class="text-muted-foreground tabular-nums">
                {grouped_digits(movement.number as u32)}
            </span>
            <span role="cell" class="truncate font-medium">
                {movement.place}
            </span>
            <span role="cell">
                <Badge variant=kind_variant_of(movement.kind)>{KINDS[movement.kind]}</Badge>
            </span>
            <span role="cell" class="text-right tabular-nums">
                {movement.units}
            </span>
            <span role="cell" class="text-muted-foreground text-right tabular-nums">
                {clock_of(movement.minutes)}
            </span>
        </div>
    }
}

#[component]
pub fn DataGrid08() -> impl IntoView {
    let first = RwSignal::new(0_usize);
    let wanted = RwSignal::new(String::new());
    let marked = RwSignal::new(None::<usize>);
    let frame = NodeRef::<Div>::new();
    let go_to = move |index: usize| {
        if let Some(frame) = frame.get_untracked() {
            frame.set_scroll_top(top_of(index) as i32);
        }
    };
    let follow_scroll = move |_: ev::Event| {
        let Some(frame) = frame.get_untracked() else {
            return;
        };
        let next = first_row_at(f64::from(frame.scroll_top()));
        if next != first.get_untracked() {
            first.set(next);
        }
    };
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let Some(index) = wanted.with_untracked(|text| wanted_row_of(text)) else {
            return;
        };
        marked.set(Some(index));
        go_to(index);
    };
    let is_wrong = move || wanted.with(|text| is_wrong_row(text));
    view! {
        <section aria-label="Stock movements" class=cn(&[GRID_CARD, "max-w-3xl"])>
            <div class=TOOLBAR>
                <h3 class="text-sm font-medium">"Movements"</h3>
                <p class=cn(&[HINT, "tabular-nums"])>{move || place_text_of(first.get())}</p>
                <form class="ml-auto flex items-center gap-1" novalidate=true on:submit=submit>
                    <Input
                        class="h-7 w-28 text-xs md:text-xs"
                        attr:inputmode="numeric"
                        attr:placeholder="Go to row"
                        attr:aria-label="Row number, from 1 to 10,000"
                        attr:aria-invalid=move || is_wrong().to_string()
                        value=wanted
                        on_value_change=move |next: String| wanted.set(next)
                    />
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label="First row"
                        on_click=move |_: ev::MouseEvent| go_to(0)
                    >
                        <ArrowUpIcon />
                    </Button>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label="Last row"
                        on_click=move |_: ev::MouseEvent| go_to(TOTAL - 1)
                    >
                        <ArrowDownIcon />
                    </Button>
                </form>
            </div>
            <div
                node_ref=frame
                role="table"
                aria-label="Movements"
                aria-rowcount=(TOTAL + 1).to_string()
                tabindex="0"
                style=format!("height:{}px", VIEW_HEIGHT + ROW_HEIGHT)
                class="hairline-t border-border focus-visible:inset-ring-ring/40 relative overflow-auto overscroll-contain outline-none focus-visible:inset-ring-2"
                on:scroll=follow_scroll
            >
                <div
                    role="row"
                    style=format!("height:{ROW_HEIGHT}px")
                    class=cn(
                        &[
                            GRID,
                            "bg-card hairline-b border-border text-muted-foreground sticky top-0 z-10 text-xs font-medium",
                        ],
                    )
                >
                    <span role="columnheader">"Row"</span>
                    <span role="columnheader">"Depot"</span>
                    <span role="columnheader">"Kind"</span>
                    <span role="columnheader" class="text-right">
                        "Units"
                    </span>
                    <span role="columnheader" class="text-right">
                        "Time"
                    </span>
                </div>
                <div role="rowgroup" class="relative min-w-xl" style=body_style()>
                    <For
                        each=move || window_of(first.get())
                        key=|index| *index
                        let:index
                    >
                        {row_view(index, marked)}
                    </For>
                </div>
            </div>
            <p class=cn(
                &[HINT, "hairline-t border-border px-3 py-2 tabular-nums"],
            )>{move || drawn_text_of(first.get())}</p>
        </section>
    }
}

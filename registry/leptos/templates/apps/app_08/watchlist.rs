use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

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
fn WatchButton(row: WatchRow, on_open: Callback<usize>) -> impl IntoView {
    let index = row.index;
    view! {
        <button
            type="button"
            aria-pressed=row.is_open.to_string()
            on:click=move |_| on_open.run(index)
            class=cn(&[ROW, row_look_of(row.is_open)])
        >
            <span class="flex min-w-0 flex-col leading-tight">
                <span class="font-medium">{row.listing.symbol}</span>
                <span class="text-muted-foreground truncate text-xs">{row.listing.name}</span>
            </span>
            <span class="flex flex-col text-end leading-tight">
                <span class="tabular-nums">{row.price}</span>
                <span class=cn(&["text-xs", move_look_of(row.is_up)])>{row.change}</span>
            </span>
        </button>
    }
}

#[component]
pub fn Watchlist(desk: RwSignal<Desk>) -> impl IntoView {
    let rows = Memo::new(move |_| desk.with(Desk::watch_rows));
    let is_empty = Memo::new(move |_| rows.with(Vec::is_empty));
    let query = Signal::derive(move || desk.with(|desk| desk.query.clone()));
    let open = Callback::new(move |index: usize| {
        desk.update(|desk| desk.open_listing(index));
    });
    let walk = move |event: ev::KeyboardEvent| {
        let step = step_of(&event.key());
        if step == 0 {
            return;
        }
        event.prevent_default();
        desk.update(|desk| desk.step_listing(step));
        focus_later(OPEN_ROW);
    };
    let buttons = move || {
        let shown = rows.get();
        shown
            .into_iter()
            .map(|row| view! { <WatchButton row=row on_open=open /> })
            .collect_view()
    };
    view! {
        <h2 class=PANEL_TITLE>"Watchlist"</h2>
        <div class="px-2 pb-2">
            <Input
                attr:r#type="search"
                attr:aria-label="Search the watchlist"
                attr:placeholder="Symbol or company"
                value=query
                on_value_change=move |text: String| desk.update(|desk| desk.query = text)
            />
        </div>
        <div
            role="group"
            aria-label="Symbols, arrow keys move between them"
            on:keydown=walk
            class="flex min-h-0 flex-1 flex-col gap-px overflow-y-auto px-1 pb-1"
        >
            {buttons}
            <Show when=move || is_empty.get()>
                <p class="text-muted-foreground px-2 py-6 text-center text-xs">
                    "No symbol matches this search."
                </p>
            </Show>
        </div>
    }
}

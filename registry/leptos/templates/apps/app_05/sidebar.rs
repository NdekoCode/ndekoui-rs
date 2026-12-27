use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CalendarCheckIcon, ChevronLeftIcon, ChevronRightIcon, PlusIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;

use super::data::{CALENDARS, NOW, TODAY};
use super::dates::{date_of, long_date_of, month_cells, month_title_of};
use super::dom::focus_later;
use super::model::{Event, time_span_of};
use super::store::{Store, act};
use super::time_grid::calendar_dot_of;

const CELL: &str = "relative grid aspect-square cursor-pointer place-items-center rounded-md text-xs tabular-nums outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/25";

const INITIALS: [&str; 7] = ["M", "T", "W", "T", "F", "S", "S"];

fn cell_tone_of(is_chosen: bool, is_today: bool, is_outside: bool) -> &'static str {
    match (is_chosen, is_today, is_outside) {
        (true, _, _) => "bg-primary text-primary-foreground font-medium",
        (false, true, _) => "bg-primary/10 text-primary-ink font-medium",
        (false, false, true) => "text-muted-foreground hover:bg-foreground/[0.04]",
        (false, false, false) => "hover:bg-foreground/[0.05]",
    }
}

fn show_day(store: Store, day: i32) {
    act(store, |agenda| agenda.go_to(day));
    focus_later("[data-sheet-open=\"calendars\"]");
}

pub fn start_event(store: Store) {
    act(store, |agenda| agenda.start_new());
    focus_later("[data-event-title]");
}

fn day_cell(store: Store, day: i32, shown_month: usize) -> impl IntoView {
    let is_chosen = Memo::new(move |_| store.with(|agenda| agenda.day == day));
    let has_events = Memo::new(move |_| store.with(|agenda| agenda.has_events_on(day)));
    let is_outside = date_of(day).month != shown_month;
    view! {
        <button
            type="button"
            aria-label=long_date_of(day)
            aria-pressed=move || is_chosen.get().to_string()
            class=move || cn(&[CELL, cell_tone_of(is_chosen.get(), day == TODAY, is_outside)])
            on:click=move |_| show_day(store, day)
        >
            {date_of(day).day}
            <Show when=move || has_events.get()>
                <span class="absolute bottom-1 size-1 rounded-full bg-current opacity-50"></span>
            </Show>
        </button>
    }
}

#[component]
fn MiniMonth(store: Store) -> impl IntoView {
    let month = Memo::new(move |_| store.with(|agenda| agenda.month));
    let heads = INITIALS.into_iter().map(|initial| {
        view! {
            <span
                aria-hidden="true"
                class="text-muted-foreground grid h-6 place-items-center text-xs"
            >
                {initial}
            </span>
        }
    });
    let heads = heads.collect_view();
    let cells = Memo::new(move |_| {
        let month = month.get();
        let shown_month = date_of(month).month;
        let cells = month_cells(month).into_iter();
        cells.map(|day| (day, shown_month)).collect::<Vec<_>>()
    });
    view! {
        <section aria-label="Pick a day" class="flex flex-col gap-1.5">
            <div class="flex h-7 items-center justify-between ps-1.5">
                <h2 class="text-[13px] font-medium">{move || month_title_of(month.get())}</h2>
                <div class="flex">
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label="Previous month"
                        on_click=move |_: ev::MouseEvent| {
                            act(store, |agenda| agenda.step_month(false));
                        }
                    >
                        <ChevronLeftIcon />
                    </Button>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label="Next month"
                        on_click=move |_: ev::MouseEvent| {
                            act(store, |agenda| agenda.step_month(true));
                        }
                    >
                        <ChevronRightIcon />
                    </Button>
                </div>
            </div>
            <div class="grid grid-cols-7 gap-px">
                {heads}
                <For
                    each=move || cells.get()
                    key=|cell| *cell
                    children=move |(day, shown_month)| day_cell(store, day, shown_month)
                />
            </div>
        </section>
    }
}

fn calendar_row(store: Store, index: usize) -> impl IntoView {
    let calendar = CALENDARS[index];
    let is_shown = Memo::new(move |_| store.with(|agenda| agenda.shown[index]));
    let count = move || store.with(|agenda| agenda.count_in(index));
    view! {
        <label class="hover:bg-foreground/[0.04] flex h-8 cursor-pointer items-center gap-2.5 rounded-md px-1.5 text-[13px] transition-colors duration-150">
            <Checkbox
                checked=is_shown
                attr:aria-label=format!("Show {}", calendar.name)
                on_checked_change=move |_: bool| {
                    act(store, |agenda| agenda.toggle_calendar(index));
                }
            />
            <span
                aria-hidden="true"
                class="size-2 shrink-0 rounded-full"
                style=calendar_dot_of(index)
            ></span>
            <span class="min-w-0 flex-1 truncate">{calendar.name}</span>
            <span class="text-muted-foreground text-xs tabular-nums">{count}</span>
        </label>
    }
}

#[component]
fn Calendars(store: Store) -> impl IntoView {
    let rows = (0..CALENDARS.len()).map(|index| calendar_row(store, index));
    let rows = rows.collect_view();
    view! {
        <section aria-label="Calendars" class="flex flex-col gap-1">
            <h2 class="text-muted-foreground px-1.5 text-xs font-medium">"Calendars"</h2>
            {rows}
        </section>
    }
}

fn next_event(event: Option<&Event>) -> AnyView {
    let Some(event) = event else {
        return view! { <p class="text-[13px]">"Nothing more. The rest of the day is yours."</p> }
            .into_any();
    };
    view! {
        <p class="truncate text-[13px] font-medium">{event.title.clone()}</p>
        <p class="text-muted-foreground text-xs tabular-nums">{time_span_of(event)}</p>
    }
    .into_any()
}

#[component]
fn UpNext(store: Store) -> impl IntoView {
    let left = Memo::new(move |_| {
        let today = store.with(|agenda| agenda.events_on(TODAY)).into_iter();
        let left = today.filter(|event| event.end > NOW);
        left.collect::<Vec<Event>>()
    });
    let count = move || {
        let count = count_of(left.with(Vec::len), "event", None);
        format!("Left today, {count}")
    };
    view! {
        <section class="bg-card hairline-ring ring-border flex flex-col gap-1 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <h2 class="text-muted-foreground text-xs">{count}</h2>
            {move || left.with(|left| next_event(left.first()))}
        </section>
    }
}

#[component]
pub fn Sidebar(store: Store) -> impl IntoView {
    view! {
        <div class="flex min-h-0 w-full flex-1 flex-col gap-5 overflow-y-auto">
            <div class="flex h-8 shrink-0 items-center gap-2 px-1.5">
                <CalendarCheckIcon class="text-primary-ink size-4.5" />
                <span class="text-sm font-semibold">"Daybook"</span>
            </div>
            <Button
                class="w-full shrink-0"
                on_click=move |_: ev::MouseEvent| start_event(store)
            >
                <PlusIcon />
                "New event"
            </Button>
            <MiniMonth store=store />
            <Calendars store=store />
            <UpNext store=store />
        </div>
    }
}

use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::model::{Day, Journal};

const DAY: &str = "focus-visible:ring-ring/25 flex min-w-0 flex-1 cursor-pointer flex-col items-center gap-1.5 rounded-lg px-1 py-2 text-xs outline-none transition-colors duration-150 focus-visible:ring-[3px] @3xl:max-w-20";

const ARC: &str = "stroke-primary fill-none transition-[stroke-dashoffset] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

fn day_look_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "bg-foreground/[0.07] font-medium";
    }
    "text-muted-foreground hover:bg-foreground/[0.03]"
}

fn arc_style_of(met: usize, total: usize) -> String {
    let left = 1.0 - met as f64 / total as f64;
    format!("stroke-dasharray:1;stroke-dashoffset:{left:.3}")
}

fn arc_look_of(met: usize) -> &'static str {
    if met == 0 {
        return "opacity-0";
    }
    ""
}

#[component]
fn StripDay(index: usize, day: Day, journal: RwSignal<Journal>) -> impl IntoView {
    let name = day.name;
    let date = day.date;
    let is_selected = Memo::new(move |_| journal.with(|journal| journal.selected == index));
    let met = Memo::new(move |_| journal.with(|journal| journal.met_count(index)));
    let total = journal.with_untracked(|journal| journal.habits.len());
    let label = move || format!("{name} {date} March, {} of {total} habits", met.get());
    view! {
        <button
            type="button"
            aria-pressed=move || is_selected.get().to_string()
            aria-label=label
            on:click=move |_| journal.update(|journal| journal.select(index))
            class=move || cn(&[DAY, day_look_of(is_selected.get())])
        >
            <span>{&name[..3]}</span>
            <span class="relative flex size-9 items-center justify-center">
                <svg
                    viewBox="0 0 36 36"
                    aria-hidden="true"
                    class="absolute inset-0 size-full -rotate-90"
                >
                    <circle
                        cx="18"
                        cy="18"
                        r="16"
                        stroke-width="3"
                        class="stroke-foreground/10 fill-none"
                    />
                    <circle
                        cx="18"
                        cy="18"
                        r="16"
                        pathLength="1"
                        stroke-width="3"
                        stroke-linecap="round"
                        class=move || cn(&[ARC, arc_look_of(met.get())])
                        style=move || arc_style_of(met.get(), total)
                    />
                </svg>
                <span class="text-foreground text-[13px] tabular-nums">{date}</span>
            </span>
        </button>
    }
}

#[component]
pub fn WeekStrip(journal: RwSignal<Journal>) -> impl IntoView {
    let days = journal
        .with_untracked(Journal::week)
        .into_iter()
        .map(|(index, day)| view! { <StripDay index=index day=day journal=journal /> })
        .collect_view();
    view! {
        <div
            role="group"
            aria-label="Last 7 days"
            class="flex shrink-0 justify-between gap-0.5 @3xl:justify-start @3xl:gap-2"
        >
            {days}
        </div>
    }
}

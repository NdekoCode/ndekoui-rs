use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::model::{DayBar, Ledger};

const BAR: &str = "w-full rounded-t-[3px] transition-[opacity,background-color] duration-150";

fn bar_look_of(bar: &DayBar, pointed: Option<u32>) -> &'static str {
    if bar.is_ahead {
        return "bg-foreground/10";
    }
    match pointed {
        None => "bg-primary",
        Some(day) if day == bar.day => "bg-primary",
        Some(_) => "bg-primary opacity-30",
    }
}

fn bar_style_of(height: f64) -> String {
    let shown = height.max(2.0);
    format!("height:{shown:.1}%")
}

fn step_of(key: &str) -> i64 {
    match key {
        "ArrowRight" => 1,
        "ArrowLeft" => -1,
        _ => 0,
    }
}

#[component]
pub fn DayChart(ledger: RwSignal<Ledger>) -> impl IntoView {
    let bars = Memo::new(move |_| ledger.with(Ledger::day_bars));
    let pointed = Memo::new(move |_| ledger.with(|ledger| ledger.pointed_day));
    let reading = Memo::new(move |_| ledger.with(Ledger::day_reading));
    let short = move || ledger.with(|ledger| ledger.month().short);
    let days = move || ledger.with(|ledger| ledger.month().days);
    let walk = move |event: ev::KeyboardEvent| {
        let step = step_of(&event.key());
        if step == 0 {
            return;
        }
        event.prevent_default();
        ledger.update(|ledger| ledger.step_day(step));
    };
    let columns = move || {
        let shown = bars.get();
        shown
            .into_iter()
            .map(|bar| {
                let day = bar.day;
                let label = bar.label.clone();
                let style = bar_style_of(bar.height);
                view! {
                    <div
                        title=label
                        on:pointerenter=move |_| {
                            ledger.update(|ledger| ledger.point_at(Some(day)));
                        }
                        class="flex min-w-0 flex-1 flex-col justify-end px-px @lg:px-0.5"
                    >
                        <span
                            class=move || cn(&[BAR, bar_look_of(&bar, pointed.get())])
                            style=style
                        ></span>
                    </div>
                }
            })
            .collect_view()
    };
    view! {
        <div class="flex flex-col gap-3">
            <div class="flex flex-wrap items-baseline justify-between gap-2">
                <h2 class="text-sm font-medium">"Spending by day"</h2>
                <p aria-live="polite" class="text-muted-foreground text-xs tabular-nums">
                    {move || reading.get()}
                </p>
            </div>
            <div
                role="group"
                tabindex="0"
                aria-label="Spending by day, arrow keys read each day"
                on:keydown=walk
                on:pointerleave=move |_| ledger.update(|ledger| ledger.point_at(None))
                class="focus-visible:ring-ring/25 flex h-36 items-stretch rounded-md outline-none focus-visible:ring-[3px]"
            >
                {columns}
            </div>
            <div class="text-muted-foreground flex justify-between text-xs tabular-nums">
                <span>{short} " 1"</span>
                <span>"Bar heights use a square root scale"</span>
                <span>{short} " " {days}</span>
            </div>
        </div>
    }
}

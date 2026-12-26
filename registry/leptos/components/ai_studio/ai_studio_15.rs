use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BellIcon, BellOffIcon, TriangleAlertIcon};

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;
use crate::components::ui::switch::Switch;

use super::parts::panel::{ENTER, HINT, PanelCard, WELL};

const DAYS: usize = 30;

const SPEND: [f64; DAYS] = [
    6.0, 7.0, 5.0, 9.0, 11.0, 4.0, 3.0, 8.0, 10.0, 12.0, 9.0, 14.0, 5.0, 4.0, 13.0, 15.0, 11.0,
    16.0, 18.0, 6.0, 5.0, 14.0, 17.0, 19.0, 15.0, 21.0, 8.0, 7.0, 18.0, 20.0,
];

const HIGHEST_DAY: f64 = 21.0;

const BAR: &str = "min-w-0 flex-1 origin-bottom rounded-t-[3px] transition-[background-color,opacity] duration-200";

#[derive(Clone, Copy, PartialEq)]
struct Alert {
    share: f64,
    title: &'static str,
    action: &'static str,
    is_on: bool,
}

const START_ALERTS: [Alert; 3] = [
    Alert {
        share: 0.5,
        title: "Half of the budget",
        action: "Send an email to the owner",
        is_on: true,
    },
    Alert {
        share: 0.8,
        title: "80% of the budget",
        action: "Email everyone with a key",
        is_on: true,
    },
    Alert {
        share: 1.0,
        title: "Budget reached",
        action: "Pause every key until next month",
        is_on: false,
    },
];

fn spent_by(day: usize) -> f64 {
    SPEND.iter().take(day).sum()
}

fn day_reaching(amount: f64) -> Option<usize> {
    let mut days = 1..=DAYS;
    days.find(|day| spent_by(*day) >= amount)
}

fn is_stopped_by(alerts: &[Alert; 3], budget: f64) -> Option<usize> {
    let last = alerts[2];
    if !last.is_on {
        return None;
    }
    day_reaching(budget * last.share)
}

fn counted_day_of(day: usize, stop: Option<usize>) -> usize {
    match stop {
        Some(stop) => day.min(stop),
        None => day,
    }
}

fn projection_of(day: usize) -> f64 {
    let pace = spent_by(day) / day as f64;
    pace * DAYS as f64
}

fn money(amount: f64) -> String {
    format!("${amount:.0}")
}

fn percent(share: f64) -> String {
    let percent = share * 100.0;
    format!("{percent:.0}%")
}

fn projection_line_of(day: usize, budget: f64, stop: Option<usize>) -> String {
    if let Some(stop) = stop.filter(|stop| *stop <= day) {
        return format!("Keys are paused since day {stop}.");
    }
    let projected = projection_of(day);
    let amount = money(projected);
    if projected > budget {
        return format!("At this pace the month ends at {amount}, above the budget.");
    }
    format!("At this pace the month ends at {amount}.")
}

fn alert_line_of(alert: &Alert, budget: f64, day: usize) -> String {
    let amount = budget * alert.share;
    if !alert.is_on {
        return "Off".to_string();
    }
    match day_reaching(amount) {
        Some(reached) if reached <= day => format!("Sent on day {reached}, at {}", money(amount)),
        _ => format!("Waits for {}", money(amount)),
    }
}

fn is_fired(alert: &Alert, budget: f64, day: usize) -> bool {
    let reached = day_reaching(budget * alert.share);
    let is_reached = reached.is_some_and(|reached| reached <= day);
    alert.is_on && is_reached
}

fn alert_class_of(is_fired: bool) -> String {
    let base = "flex items-center gap-3 p-3 transition-colors duration-200";
    if is_fired {
        return cn(&[WELL, base, "bg-warning/10"]);
    }
    cn(&[WELL, base])
}

fn bar_class_of(index: usize, day: usize, stop: Option<usize>) -> String {
    let is_ahead = index >= day;
    let is_paused = stop.is_some_and(|stop| index >= stop);
    if is_ahead {
        return cn(&[BAR, "bg-foreground/10"]);
    }
    if is_paused {
        return cn(&[BAR, "bg-foreground/10 opacity-50"]);
    }
    cn(&[BAR, "bg-primary"])
}

fn bar_style_of(index: usize) -> String {
    let share = SPEND[index] / HIGHEST_DAY * 100.0;
    format!("height:{share:.1}%")
}

fn fill_style_of(share: f64) -> String {
    let shown = share.min(1.0);
    format!("scale:{shown:.4} 1")
}

fn fill_class_of(share: f64) -> &'static str {
    if share >= 1.0 {
        return "bg-destructive absolute inset-0 origin-left transition-[scale,background-color] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";
    }
    if share >= 0.8 {
        return "bg-warning absolute inset-0 origin-left transition-[scale,background-color] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";
    }
    "bg-primary absolute inset-0 origin-left transition-[scale,background-color] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none"
}

fn tick_style_of(share: f64) -> String {
    let left = share * 100.0;
    format!("left:{left}%")
}

#[component]
fn AlertRow(
    index: usize,
    alerts: RwSignal<[Alert; 3]>,
    budget: RwSignal<f64>,
    day: RwSignal<usize>,
) -> impl IntoView {
    let alert = move || alerts.get()[index];
    let fired = Memo::new(move |_| is_fired(&alert(), budget.get(), day.get()));
    let is_on = Signal::derive(move || alert().is_on);
    let row_class = Signal::derive(move || alert_class_of(fired.get()));
    let change = move |next: bool| alerts.update(|current| current[index].is_on = next);
    let line = move || {
        let current = alert();
        let state = alert_line_of(&current, budget.get(), day.get());
        format!("{}. {state}", current.action)
    };
    let resting = move || {
        view! {
            <Show when=move || is_on.get() fallback=|| view! { <BellOffIcon /> }>
                <BellIcon />
            </Show>
        }
    };
    view! {
        <Label class=row_class>
            <span class="text-muted-foreground [&_svg]:size-4">
                <Show when=move || fired.get() fallback=resting>
                    <TriangleAlertIcon class=cn(&["text-warning-foreground", ENTER]) />
                </Show>
            </span>
            <span class="flex min-w-0 flex-1 flex-col gap-1">
                <span>{START_ALERTS[index].title}</span>
                <span class="text-muted-foreground text-xs leading-normal font-normal text-pretty">
                    {line}
                </span>
            </span>
            <Switch checked=is_on on_checked_change=change />
        </Label>
    }
}

#[component]
pub fn AiStudio15() -> impl IntoView {
    let budget = RwSignal::new(300.0);
    let day = RwSignal::new(18_usize);
    let alerts = RwSignal::new(START_ALERTS);
    let stop = Memo::new(move |_| is_stopped_by(&alerts.get(), budget.get()));
    let spent = move || spent_by(counted_day_of(day.get(), stop.get()));
    let share = move || spent() / budget.get();
    let day_value = Signal::derive(move || vec![day.get() as f64]);
    let budget_value = Signal::derive(move || vec![budget.get()]);
    let change_day = move |next: Vec<f64>| day.set(next[0] as usize);
    let change_budget = move |next: Vec<f64>| budget.set(next[0]);
    let ticks = move || {
        let current = alerts.get();
        let shown = current
            .into_iter()
            .filter(|alert| alert.is_on && alert.share < 1.0);
        let ticks = shown.map(|alert| {
            view! {
                <span
                    class="bg-foreground/50 absolute top-0 h-3.5 w-px"
                    style=tick_style_of(alert.share)
                ></span>
            }
        });
        ticks.collect_view()
    };
    let bars = (0..DAYS).map(move |index| {
        let class = move || bar_class_of(index, day.get(), stop.get());
        view! { <span class=class style=bar_style_of(index)></span> }
    });
    let rows = (0..START_ALERTS.len()).map(move |index| {
        view! { <AlertRow index=index alerts=alerts budget=budget day=day /> }
    });

    view! {
        <PanelCard
            class="max-w-2xl"
            title="Usage and budget"
            hint="Move the day to see when each alert goes out."
            note="Illustrative spend for a fictional workspace."
        >
            <div class="flex flex-col gap-2">
                <div class="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
                    <p class="text-2xl font-semibold tabular-nums">
                        {move || money(spent())}
                        <span class="text-muted-foreground text-[13px] font-normal">
                            {move || format!(" of {}", money(budget.get()))}
                        </span>
                    </p>
                    <span class="text-[13px] tabular-nums">
                        {move || format!("{} used", percent(share()))}
                    </span>
                </div>
                <div aria-hidden="true" class="relative pb-1.5">
                    <div class="bg-foreground/10 relative h-2 overflow-hidden rounded-full">
                        <span
                            class=move || fill_class_of(share())
                            style=move || fill_style_of(share())
                        ></span>
                    </div>
                    {ticks}
                </div>
                <p aria-live="polite" class=HINT>
                    {move || projection_line_of(day.get(), budget.get(), stop.get())}
                </p>
            </div>
            <div aria-hidden="true" class="flex h-24 items-end gap-[3px]">
                {bars.collect_view()}
            </div>
            <div class="grid gap-5 sm:grid-cols-2">
                <div class="flex flex-col gap-2.5">
                    <div class="flex justify-between text-[13px]">
                        <span>"Day of the month"</span>
                        <span class="tabular-nums">{move || day.get()}</span>
                    </div>
                    <Slider
                        value=day_value
                        min=1.0
                        max=30.0
                        step=1.0
                        thumb_labels=vec!["Day of the month".to_string()]
                        on_value_change=change_day
                    />
                </div>
                <div class="flex flex-col gap-2.5">
                    <div class="flex justify-between text-[13px]">
                        <span>"Monthly budget"</span>
                        <span class="tabular-nums">{move || money(budget.get())}</span>
                    </div>
                    <Slider
                        value=budget_value
                        min=100.0
                        max=500.0
                        step=20.0
                        thumb_labels=vec!["Monthly budget in dollars".to_string()]
                        on_value_change=change_budget
                    />
                </div>
            </div>
            <div class="flex flex-col gap-1.5">{rows.collect_view()}</div>
        </PanelCard>
    }
}

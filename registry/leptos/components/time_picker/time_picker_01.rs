use leptos::ev;
use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::switch::Switch;
use crate::components::ui::time_picker::{HourCycle, TimePicker};

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-xl flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const ROW: &str = "grid min-h-14 grid-cols-[1fr_auto] items-center gap-x-3 gap-y-2 sm:grid-cols-[7rem_2.5rem_1fr]";

const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

const HOUR: u16 = 60;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Opening {
    is_open: bool,
    from: Option<u16>,
    to: Option<u16>,
}

const WEEKDAY: Opening = Opening {
    is_open: true,
    from: Some(9 * HOUR),
    to: Some(18 * HOUR),
};

const CLOSED: Opening = Opening {
    is_open: false,
    from: Some(10 * HOUR),
    to: Some(16 * HOUR),
};

fn first_week() -> Vec<Opening> {
    vec![CLOSED, WEEKDAY, WEEKDAY, WEEKDAY, WEEKDAY, WEEKDAY, CLOSED]
}

fn error_of(opening: Opening) -> Option<&'static str> {
    let from = opening.from?;
    let to = opening.to?;
    let is_backwards = to <= from;
    is_backwards.then_some("Closes before it opens")
}

fn minutes_of(opening: Opening) -> u16 {
    let is_wrong = error_of(opening).is_some();
    if !opening.is_open || is_wrong {
        return 0;
    }
    let from = opening.from.unwrap_or_default();
    let to = opening.to.unwrap_or(from);
    to.saturating_sub(from)
}

fn total_text_of(week: &[Opening]) -> String {
    let minutes: u16 = week.iter().map(|opening| minutes_of(*opening)).sum();
    let hours = minutes / HOUR;
    let rest = minutes % HOUR;
    if rest == 0 {
        return format!("Open {hours} hours a week");
    }
    format!("Open {hours} h {rest} a week")
}

fn has_problem(week: &[Opening]) -> bool {
    let mut open = week.iter().filter(|opening| opening.is_open);
    open.any(|opening| error_of(*opening).is_some())
}

fn copy_first_open(week: &mut [Opening]) {
    let Some(model) = week.iter().find(|opening| opening.is_open).copied() else {
        return;
    };
    for opening in week.iter_mut().filter(|opening| opening.is_open) {
        *opening = model;
    }
}

#[component]
pub fn TimePicker01() -> impl IntoView {
    let week = RwSignal::new(first_week());
    let saved = RwSignal::new(first_week());
    let total = move || week.with(|week| total_text_of(week));
    let is_changed = Memo::new(move |_| week.get() != saved.get());
    let is_blocked =
        Signal::derive(move || !is_changed.get() || week.with(|week| has_problem(week)));
    let rows = DAYS.into_iter().enumerate().map(move |(index, day)| {
        let opening = Memo::new(move |_| week.with(|week| week[index]));
        let is_open = Memo::new(move |_| opening.get().is_open);
        let from = Signal::derive(move || opening.get().from);
        let to = Signal::derive(move || opening.get().to);
        let error = MaybeProp::derive(move || error_of(opening.get()).map(str::to_string));
        let closed = || {
            view! {
                <p class="text-muted-foreground col-span-2 text-xs max-sm:pb-4 sm:col-span-1">"Closed"</p>
            }
        };
        view! {
            <div class=ROW>
                <span class="text-[13px] font-medium">{day}</span>
                <Switch
                    attr:aria-label=format!("Open on {day}")
                    checked=MaybeProp::derive(move || Some(is_open.get()))
                    on_checked_change=move |next: bool| {
                        week.update(|week| week[index].is_open = next)
                    }
                />
                <Show when=move || is_open.get() fallback=closed>
                    <div class="col-span-2 grid grid-cols-2 gap-2 pb-2 transition-opacity duration-200 sm:col-span-1 starting:opacity-0">
                        <TimePicker
                            label="Opens"
                            value=from
                            hour_cycle=HourCycle::TwentyFour
                            minute_step=15
                            on_value_change={move |next: Option<u16>| {
                                week.update(|week| week[index].from = next)
                            }}
                        />
                        <TimePicker
                            label="Closes"
                            value=to
                            hour_cycle=HourCycle::TwentyFour
                            minute_step=15
                            error=error
                            on_value_change={move |next: Option<u16>| {
                                week.update(|week| week[index].to = next)
                            }}
                        />
                    </div>
                </Show>
            </div>
        }
    });
    view! {
        <section aria-label="Opening hours" class=CARD>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <div>
                    <h3 class="text-sm font-medium">"Opening hours"</h3>
                    <p aria-live="polite" class="text-muted-foreground text-xs tabular-nums">
                        {total}
                    </p>
                </div>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=move |_: ev::MouseEvent| week.update(|week| copy_first_open(week))
                >
                    "Same hours every open day"
                </Button>
            </div>
            <div class="flex flex-col">{rows.collect_view()}</div>
            <div class="flex justify-end gap-2">
                <Button
                    variant=ButtonVariant::Ghost
                    disabled=Signal::derive(move || !is_changed.get())
                    on_click=move |_: ev::MouseEvent| week.set(saved.get_untracked())
                >
                    "Discard"
                </Button>
                <Button
                    disabled=is_blocked
                    on_click=move |_: ev::MouseEvent| saved.set(week.get_untracked())
                >
                    "Save the hours"
                </Button>
            </div>
        </section>
    }
}

use dioxus::prelude::*;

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
pub fn TimePicker01() -> Element {
    let mut week = use_signal(first_week);
    let mut saved = use_signal(first_week);
    let total = total_text_of(&week.read());
    let is_changed = *week.read() != *saved.read();
    let is_blocked = !is_changed || has_problem(&week.read());
    rsx! {
        section { aria_label: "Opening hours", class: CARD,
            div { class: "flex flex-wrap items-center justify-between gap-2",
                div {
                    h3 { class: "text-sm font-medium", "Opening hours" }
                    p { "aria-live": "polite", class: "text-muted-foreground text-xs tabular-nums", "{total}" }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| copy_first_open(&mut week.write()),
                    "Same hours every open day"
                }
            }
            div { class: "flex flex-col",
                for (index , opening) in week.cloned().into_iter().enumerate() {
                    div { key: "{DAYS[index]}", class: ROW,
                        span { class: "text-[13px] font-medium", "{DAYS[index]}" }
                        Switch {
                            aria_label: "Open on {DAYS[index]}",
                            checked: opening.is_open,
                            on_checked_change: move |next: bool| week.write()[index].is_open = next,
                        }
                        if opening.is_open {
                            div { class: "col-span-2 grid grid-cols-2 gap-2 pb-2 transition-opacity duration-200 sm:col-span-1 starting:opacity-0",
                                TimePicker {
                                    label: "Opens",
                                    value: opening.from,
                                    hour_cycle: HourCycle::TwentyFour,
                                    minute_step: 15,
                                    on_value_change: move |next: Option<u16>| week.write()[index].from = next,
                                }
                                TimePicker {
                                    label: "Closes",
                                    value: opening.to,
                                    hour_cycle: HourCycle::TwentyFour,
                                    minute_step: 15,
                                    error: error_of(opening).map(str::to_string),
                                    on_value_change: move |next: Option<u16>| week.write()[index].to = next,
                                }
                            }
                        } else {
                            p { class: "text-muted-foreground col-span-2 text-xs max-sm:pb-4 sm:col-span-1", "Closed" }
                        }
                    }
                }
            }
            div { class: "flex justify-end gap-2",
                Button {
                    variant: ButtonVariant::Ghost,
                    disabled: !is_changed,
                    onclick: move |_| week.set(saved.cloned()),
                    "Discard"
                }
                Button { disabled: is_blocked, onclick: move |_| saved.set(week.cloned()), "Save the hours" }
            }
        }
    }
}

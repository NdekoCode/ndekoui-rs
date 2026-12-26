use dioxus::prelude::*;
use ndekoui_dioxus::icons::{AlarmClockIcon, PlusIcon, XIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::time_picker::{HourCycle, TimePicker, time_text_of};

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-md flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const DOT: &str = "bg-primary absolute top-1/2 size-2.5 -translate-x-1/2 -translate-y-1/2 rounded-full transition-[left,scale] duration-200 ease-(--ease-out-strong) starting:scale-0 motion-reduce:transition-none";

const NOW: u16 = 13 * 60 + 20;

const DAY: u16 = 24 * 60;

const FIRST_DOSES: [u16; 3] = [8 * 60, 14 * 60, 21 * 60 + 30];

const MOST: usize = 6;

const CLOSE_GAP: u16 = 180;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Dose {
    id: u32,
    time: Option<u16>,
}

fn first_doses() -> Vec<Dose> {
    let doses = FIRST_DOSES.into_iter().zip(1..);
    let doses = doses.map(|(time, id)| Dose {
        id,
        time: Some(time),
    });
    doses.collect()
}

fn with_one_more(doses: &[Dose]) -> Vec<Dose> {
    let highest = doses.iter().map(|dose| dose.id).max();
    let mut next = doses.to_vec();
    next.push(Dose {
        id: highest.unwrap_or_default() + 1,
        time: None,
    });
    next
}

fn times_of(doses: &[Dose]) -> Vec<u16> {
    let mut times: Vec<u16> = doses.iter().filter_map(|dose| dose.time).collect();
    times.sort_unstable();
    times
}

fn next_text_of(doses: &[Dose]) -> String {
    let times = times_of(doses);
    let Some(first) = times.first().copied() else {
        return "No reminder is set.".to_string();
    };
    let today = times.iter().find(|time| **time > NOW).copied();
    let Some(next) = today else {
        return format!(
            "Next one tomorrow at {}.",
            time_text_of(first, HourCycle::Twelve)
        );
    };
    let wait = next - NOW;
    format!("Next one in {} h {}.", wait / 60, wait % 60)
}

fn warning_of(doses: &[Dose], dose: Dose) -> Option<String> {
    let time = dose.time?;
    let others = doses.iter().filter(|other| other.id != dose.id);
    let mut times = others.filter_map(|other| other.time);
    let near = times.find(|other| other.abs_diff(time) < CLOSE_GAP)?;
    let other = time_text_of(near, HourCycle::Twelve);
    Some(format!("Less than 3 hours from {other}"))
}

fn place_of(time: u16) -> String {
    let share = f64::from(time) / f64::from(DAY) * 100.0;
    format!("left:{share:.2}%")
}

#[component]
pub fn TimePicker03() -> Element {
    let mut doses = use_signal(first_doses);
    let next_text = next_text_of(&doses.read());
    let is_full = doses.read().len() >= MOST;
    let is_empty = doses.read().is_empty();
    let mut set_time = move |id: u32, time: Option<u16>| {
        let mut listed = doses.write();
        let found = listed.iter_mut().find(|dose| dose.id == id);
        if let Some(dose) = found {
            dose.time = time;
        }
    };
    let add = move |_: MouseEvent| {
        let next = with_one_more(&doses.read());
        doses.set(next);
    };
    rsx! {
        section { aria_label: "Medicine reminders", class: CARD,
            div {
                h3 { class: "text-sm font-medium", "Eye drops, left eye" }
                p { "aria-live": "polite", class: "text-muted-foreground text-xs tabular-nums", "It is {time_text_of(NOW, HourCycle::Twelve)}. {next_text}" }
            }
            div { "aria-hidden": "true", class: "bg-foreground/[0.06] relative mx-1 h-1 rounded-full",
                span { class: "bg-foreground/50 absolute -inset-y-1.5 w-px", style: place_of(NOW) }
                for dose in doses.cloned() {
                    if let Some(time) = dose.time {
                        span { key: "{dose.id}", class: DOT, style: place_of(time) }
                    }
                }
            }
            if is_empty {
                EmptyState {
                    title: "No reminder left",
                    description: "Add a time and the phone rings then.",
                    icon: rsx! {
                        AlarmClockIcon {}
                    },
                }
            }
            ul { class: "flex flex-col gap-3",
                for dose in doses.cloned() {
                    li { key: "{dose.id}", class: "flex items-end gap-2 transition-opacity duration-200 starting:opacity-0",
                        TimePicker {
                            class: "min-w-0 flex-1",
                            label: "Reminder",
                            value: dose.time,
                            hour_cycle: HourCycle::Twelve,
                            description: warning_of(&doses.read(), dose),
                            on_value_change: move |next: Option<u16>| set_time(dose.id, next),
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Icon,
                            class: "mt-6 shrink-0 self-start",
                            aria_label: "Remove this reminder",
                            onclick: move |_| doses.write().retain(|listed| listed.id != dose.id),
                            XIcon {}
                        }
                    }
                }
            }
            Button { variant: ButtonVariant::Outline, disabled: is_full, onclick: add,
                PlusIcon {}
                "Add a reminder"
            }
        }
    }
}

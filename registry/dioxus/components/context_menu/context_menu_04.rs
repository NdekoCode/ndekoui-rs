use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::context_menu::{
    ContextMenu, ContextMenuContent, ContextMenuGroup, ContextMenuGroupLabel, ContextMenuItem,
    ContextMenuRadioGroup, ContextMenuRadioItem, ContextMenuSeparator, ContextMenuTrigger,
};

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-md flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const CELL: &str = "focus-visible:ring-ring/25 flex h-14 w-full cursor-default flex-col items-start justify-between rounded-md p-1.5 text-left text-xs transition-colors duration-150 outline-none select-none focus-visible:ring-[3px]";

const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

const NOTHING: &str = "none";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Shift {
    value: &'static str,
    label: &'static str,
    short: &'static str,
    hours: u32,
    tone: &'static str,
}

const SHIFTS: [Shift; 3] = [
    Shift {
        value: "early",
        label: "Early, 7 am to 3 pm",
        short: "Early",
        hours: 8,
        tone: "bg-info/15",
    },
    Shift {
        value: "late",
        label: "Late, 3 pm to 9 pm",
        short: "Late",
        hours: 6,
        tone: "bg-warning/15",
    },
    Shift {
        value: "off",
        label: "Day off",
        short: "Off",
        hours: 0,
        tone: "bg-success/10",
    },
];

fn first_week() -> Vec<&'static str> {
    vec![
        "early", "early", "late", NOTHING, "early", "off", "off", "late", "late", "early", "early",
        NOTHING, "off", "off",
    ]
}

fn shift_of(value: &str) -> Option<Shift> {
    SHIFTS.into_iter().find(|shift| shift.value == value)
}

fn known_value_of(value: &str) -> &'static str {
    shift_of(value).map(|shift| shift.value).unwrap_or(NOTHING)
}

fn hours_of(days: &[&'static str]) -> u32 {
    let shifts = days.iter().filter_map(|day| shift_of(day));
    shifts.map(|shift| shift.hours).sum()
}

fn open_text_of(days: &[&'static str]) -> String {
    let open = days.iter().filter(|day| **day == NOTHING).count();
    match open {
        0 => "Every day is planned".to_string(),
        1 => "1 day left to plan".to_string(),
        _ => format!("{open} days left to plan"),
    }
}

fn day_name_of(index: usize) -> String {
    let weekday = WEEKDAYS[index % WEEKDAYS.len()];
    let number = index + 5;
    format!("{weekday} {number}")
}

fn tone_of(value: &str) -> &'static str {
    let Some(shift) = shift_of(value) else {
        return "hairline-border border-dashed border-foreground/20";
    };
    shift.tone
}

fn short_of(value: &str) -> &'static str {
    shift_of(value).map(|shift| shift.short).unwrap_or("Open")
}

#[component]
fn DayCell(
    index: usize,
    value: &'static str,
    on_plan: EventHandler<&'static str>,
    on_repeat: EventHandler<()>,
) -> Element {
    let name = day_name_of(index);
    let short = short_of(value);
    let is_open = value == NOTHING;
    rsx! {
        li {
            ContextMenu {
                ContextMenuTrigger {
                    button {
                        r#type: "button",
                        aria_label: "{name}, {short}",
                        class: cn(&[CELL, tone_of(value)]),
                        span { class: "text-muted-foreground tabular-nums", "{index + 5}" }
                        span { class: "max-w-full truncate font-medium", "{short}" }
                    }
                }
                ContextMenuContent { label: "Plan {name}", class: "min-w-52",
                    ContextMenuGroup {
                        ContextMenuGroupLabel { "{name}" }
                        ContextMenuRadioGroup {
                            value,
                            on_value_change: move |next: String| on_plan.call(known_value_of(&next)),
                            for shift in SHIFTS {
                                ContextMenuRadioItem {
                                    key: "{shift.value}",
                                    value: shift.value,
                                    close_on_click: true,
                                    "{shift.label}"
                                }
                            }
                        }
                    }
                    ContextMenuSeparator {}
                    ContextMenuItem { disabled: is_open, onclick: move |_| on_repeat.call(()),
                        "Repeat to the end of the week"
                    }
                    ContextMenuItem { disabled: is_open, onclick: move |_| on_plan.call(NOTHING),
                        "Clear the day"
                    }
                }
            }
        }
    }
}

#[component]
pub fn ContextMenu04() -> Element {
    let mut days = use_signal(first_week);
    let mut repeat = move |index: usize| {
        let mut listed = days.write();
        let value = listed[index];
        let week_end = (index / WEEKDAYS.len() + 1) * WEEKDAYS.len();
        listed[index..week_end].fill(value);
    };
    let hours = hours_of(&days.read());
    let open_text = open_text_of(&days.read());
    rsx! {
        section { aria_label: "Shift planner", class: CARD,
            div { class: "flex items-baseline justify-between gap-3",
                h3 { class: "text-sm font-medium", "Naledi's shifts, October" }
                p { class: "text-muted-foreground text-xs tabular-nums", "{hours} hours" }
            }
            div {
                "aria-hidden": "true",
                class: "text-muted-foreground grid grid-cols-7 gap-1 px-1.5 text-[11px]",
                for weekday in WEEKDAYS {
                    span { key: "{weekday}", "{weekday}" }
                }
            }
            ul { class: "grid grid-cols-7 gap-1",
                for (index , value) in days.cloned().into_iter().enumerate() {
                    DayCell {
                        key: "{index}",
                        index,
                        value,
                        on_plan: move |next: &'static str| days.write()[index] = next,
                        on_repeat: move |_| repeat(index),
                    }
                }
            }
            div { class: "text-muted-foreground flex flex-wrap justify-between gap-x-4 gap-y-1 text-xs",
                p { "Right press or hold a day to plan it." }
                p { "aria-live": "polite", "{open_text}" }
            }
        }
    }
}

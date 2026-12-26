use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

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
    #[prop(into)] value: Signal<&'static str>,
    #[prop(into)] on_plan: Callback<&'static str>,
    #[prop(into)] on_repeat: Callback<()>,
) -> impl IntoView {
    let name = StoredValue::new(day_name_of(index));
    let short = move || short_of(value.get());
    let is_open = Signal::derive(move || value.get() == NOTHING);
    let label = move || format!("{}, {}", name.get_value(), short());
    let held = MaybeProp::derive(move || Some(value.get().to_string()));
    view! {
        <li>
            <ContextMenu>
                <ContextMenuTrigger>
                    <button
                        type="button"
                        aria-label=label
                        class=move || cn(&[CELL, tone_of(value.get())])
                    >
                        <span class="text-muted-foreground tabular-nums">{index + 5}</span>
                        <span class="max-w-full truncate font-medium">{short}</span>
                    </button>
                </ContextMenuTrigger>
                <ContextMenuContent label=format!("Plan {}", name.get_value()) class="min-w-52">
                    <ContextMenuGroup>
                        <ContextMenuGroupLabel>{name.get_value()}</ContextMenuGroupLabel>
                        <ContextMenuRadioGroup
                            value=held
                            on_value_change=move |next: String| on_plan.run(known_value_of(&next))
                        >
                            {SHIFTS
                                .into_iter()
                                .map(|shift| {
                                    view! {
                                        <ContextMenuRadioItem value=shift.value close_on_click=true>
                                            {shift.label}
                                        </ContextMenuRadioItem>
                                    }
                                })
                                .collect_view()}
                        </ContextMenuRadioGroup>
                    </ContextMenuGroup>
                    <ContextMenuSeparator />
                    <ContextMenuItem
                        disabled=is_open
                        on_click=move |_: ev::MouseEvent| on_repeat.run(())
                    >
                        "Repeat to the end of the week"
                    </ContextMenuItem>
                    <ContextMenuItem
                        disabled=is_open
                        on_click=move |_: ev::MouseEvent| on_plan.run(NOTHING)
                    >
                        "Clear the day"
                    </ContextMenuItem>
                </ContextMenuContent>
            </ContextMenu>
        </li>
    }
}

#[component]
pub fn ContextMenu04() -> impl IntoView {
    let days = RwSignal::new(first_week());
    let repeat = move |index: usize| {
        days.update(|days| {
            let value = days[index];
            let week_end = (index / WEEKDAYS.len() + 1) * WEEKDAYS.len();
            days[index..week_end].fill(value);
        });
    };
    let hours = move || {
        let hours = days.with(|days| hours_of(days));
        format!("{hours} hours")
    };
    let open_text = move || days.with(|days| open_text_of(days));
    let count = days.with_untracked(Vec::len);
    let cells = (0..count).map(move |index| {
        let value = Signal::derive(move || days.with(|days| days[index]));
        view! {
            <DayCell
                index=index
                value=value
                on_plan=move |next: &'static str| days.update(|days| days[index] = next)
                on_repeat=move |_: ()| repeat(index)
            />
        }
    });
    let weekdays = WEEKDAYS
        .into_iter()
        .map(|weekday| view! { <span>{weekday}</span> });
    view! {
        <section aria-label="Shift planner" class=CARD>
            <div class="flex items-baseline justify-between gap-3">
                <h3 class="text-sm font-medium">"Naledi's shifts, October"</h3>
                <p class="text-muted-foreground text-xs tabular-nums">{hours}</p>
            </div>
            <div
                aria-hidden="true"
                class="text-muted-foreground grid grid-cols-7 gap-1 px-1.5 text-[11px]"
            >
                {weekdays.collect_view()}
            </div>
            <ul class="grid grid-cols-7 gap-1">{cells.collect_view()}</ul>
            <div class="text-muted-foreground flex flex-wrap justify-between gap-x-4 gap-y-1 text-xs">
                <p>"Right press or hold a day to plan it."</p>
                <p aria-live="polite">{open_text}</p>
            </div>
        </section>
    }
}

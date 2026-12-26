use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::TriangleAlertIcon;
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::words::count_of;
use crate::components::ui::page_moves::focus_on;

use super::parts::looks::CARD;

const DAYS: usize = 60;

const NARROW_START: usize = DAYS / 2;

struct Trouble {
    day: usize,
    minutes: usize,
    text: &'static str,
}

struct Service {
    name: &'static str,
    text: &'static str,
    troubles: &'static [Trouble],
}

const SERVICES: [Service; 4] = [
    Service {
        name: "Online shop",
        text: "Orders and accounts",
        troubles: &[
            Trouble {
                day: 14,
                minutes: 22,
                text: "Slow pages after a busy newsletter",
            },
            Trouble {
                day: 47,
                minutes: 130,
                text: "New orders were refused",
            },
        ],
    },
    Service {
        name: "Payments",
        text: "Cards and transfers",
        troubles: &[Trouble {
            day: 47,
            minutes: 96,
            text: "The bank did not answer",
        }],
    },
    Service {
        name: "Van tracking",
        text: "The map and the messages",
        troubles: &[
            Trouble {
                day: 5,
                minutes: 40,
                text: "Positions arrived late",
            },
            Trouble {
                day: 30,
                minutes: 15,
                text: "Positions arrived late",
            },
            Trouble {
                day: 59,
                minutes: 25,
                text: "The map shows the last known place",
            },
        ],
    },
    Service {
        name: "Receipts",
        text: "Letters by mail",
        troubles: &[],
    },
];

const LONG_MINUTES: usize = 60;

const DAY_BAR: &str = "focus-visible:ring-ring/50 h-8 min-w-0 flex-1 cursor-pointer rounded-xs outline-none transition-[opacity,scale] duration-150 hover:scale-y-110 focus-visible:ring-[3px] motion-reduce:transition-none";

fn trouble_on(service: usize, day: usize) -> Option<&'static Trouble> {
    let mut troubles = SERVICES[service].troubles.iter();
    troubles.find(|trouble| trouble.day == day)
}

fn day_class_of(service: usize, day: usize) -> &'static str {
    match trouble_on(service, day) {
        None => "bg-success/70",
        Some(trouble) if trouble.minutes < LONG_MINUTES => "bg-warning",
        Some(_) => "bg-destructive",
    }
}

fn day_text_of(day: usize) -> String {
    match DAYS - 1 - day {
        0 => "Today".to_string(),
        1 => "Yesterday".to_string(),
        ago => format!("{ago} days ago"),
    }
}

fn trouble_text_of(service: usize, day: usize) -> String {
    match trouble_on(service, day) {
        Some(trouble) => format!("{}, {} minutes", trouble.text, trouble.minutes),
        None => "Nothing to report".to_string(),
    }
}

fn day_label_of(service: usize, day: usize) -> String {
    format!("{}: {}", day_text_of(day), trouble_text_of(service, day))
}

fn uptime_text_of(service: usize) -> String {
    let troubles = SERVICES[service].troubles.iter();
    let lost: usize = troubles.map(|trouble| trouble.minutes).sum();
    let whole = DAYS * 24 * 60;
    let share = (whole - lost) as f64 * 100.0 / whole as f64;
    format!("{share:.2}%")
}

fn is_down_today(service: usize) -> bool {
    trouble_on(service, DAYS - 1).is_some()
}

fn affected_today() -> usize {
    let services = 0..SERVICES.len();
    services.filter(|service| is_down_today(*service)).count()
}

fn headline() -> String {
    match affected_today() {
        0 => "Everything works".to_string(),
        count => format!(
            "{} running with a problem",
            count_of(count, "service", None)
        ),
    }
}

fn moved_day(day: usize, key: &str) -> Option<usize> {
    match key {
        "ArrowLeft" => Some(day.saturating_sub(1)),
        "ArrowRight" => Some((day + 1).min(DAYS - 1)),
        "Home" => Some(0),
        "End" => Some(DAYS - 1),
        _ => None,
    }
}

fn day_id_of(base: &str, service: usize, day: usize) -> String {
    format!("{base}-{service}-{day}")
}

fn tab_stop_of(is_stop: bool) -> &'static str {
    if is_stop {
        return "0";
    }
    "-1"
}

fn narrow_class_of(day: usize) -> &'static str {
    if day < NARROW_START {
        return "max-sm:hidden";
    }
    ""
}

#[component]
fn ServiceRow(service: usize) -> impl IntoView {
    let day = RwSignal::new(DAYS - 1);
    let id = use_id();
    let base = RwSignal::new(id);
    let press_key = move |event: ev::KeyboardEvent| {
        let current = *day.read_untracked();
        if let Some(next) = moved_day(current, &event.key()) {
            event.prevent_default();
            if next == 0 {
                focus_on(&day_id_of(&base.read_untracked(), service, NARROW_START));
            }
            focus_on(&day_id_of(&base.read_untracked(), service, next));
        }
    };
    view! {
        <li class="hairline-b border-border flex flex-col gap-2 px-4 py-4 last:border-b-0">
            <div class="flex items-baseline justify-between gap-3">
                <div class="flex min-w-0 flex-col">
                    <h4 class="text-[13px] font-medium">{SERVICES[service].name}</h4>
                    <p class="text-muted-foreground text-xs">{SERVICES[service].text}</p>
                </div>
                <p class="text-muted-foreground shrink-0 text-xs tabular-nums">
                    {uptime_text_of(service)}
                </p>
            </div>
            <div
                role="group"
                aria-label=format!("{}, last 60 days", SERVICES[service].name)
                class="flex gap-0.5 sm:gap-[3px]"
                on:keydown=press_key
                on:pointerleave=move |_| day.set(DAYS - 1)
            >
                <For each=move || 0..DAYS key=|index| *index let:index>
                    <button
                        type="button"
                        id=day_id_of(&base.read_untracked(), service, index)
                        tabindex=move || tab_stop_of(*day.read() == index)
                        aria-label=day_label_of(service, index)
                        class=cn(&[DAY_BAR, day_class_of(service, index), narrow_class_of(index)])
                        on:pointerenter=move |_| day.set(index)
                        on:focus=move |_| day.set(index)
                        on:click=move |_| day.set(index)
                    ></button>
                </For>
            </div>
            <p class="flex items-baseline gap-2 text-xs">
                <span class="font-medium tabular-nums">{move || day_text_of(*day.read())}</span>
                <span class="text-muted-foreground min-w-0 truncate">
                    {move || trouble_text_of(service, *day.read())}
                </span>
            </p>
        </li>
    }
}

#[component]
pub fn Trace04() -> impl IntoView {
    view! {
        <section aria-label="Status of the services" class="flex w-full max-w-3xl flex-col gap-4">
            <div class="flex items-center gap-3">
                <span
                    class="bg-warning/15 text-warning-foreground flex size-10 shrink-0 items-center justify-center rounded-full"
                >
                    <TriangleAlertIcon class="size-5" />
                </span>
                <div class="flex flex-col">
                    <h3 class="text-lg font-semibold">{headline()}</h3>
                    <p class="text-muted-foreground text-xs">
                        "The last 60 days, illustrative figures"
                        <span class="sm:hidden">". The bars show the last 30."</span>
                    </p>
                </div>
            </div>
            <ul class=CARD>
                <For each=move || 0..SERVICES.len() key=|service| *service let:service>
                    <ServiceRow service=service />
                </For>
            </ul>
            <ul aria-label="Colours" class="text-muted-foreground flex flex-wrap gap-4 text-xs">
                <li class="flex items-center gap-1.5">
                    <span class="bg-success/70 size-2.5 rounded-xs"></span>
                    "Nothing to report"
                </li>
                <li class="flex items-center gap-1.5">
                    <span class="bg-warning size-2.5 rounded-xs"></span>
                    "Under an hour"
                </li>
                <li class="flex items-center gap-1.5">
                    <span class="bg-destructive size-2.5 rounded-xs"></span>
                    "An hour or more"
                </li>
            </ul>
        </section>
    }
}

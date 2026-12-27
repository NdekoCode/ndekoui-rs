use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BellIcon, BellOffIcon, CalendarIcon, ChevronDownIcon};

use self::parts::panel::{ILLUSTRATIVE, Panel};
use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::live_region::LiveRegion;
use crate::components::segments::{Segment, Segments};

const ROW_BUTTON: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.03] flex min-h-12 min-w-0 flex-1 cursor-pointer items-center gap-3 rounded-md px-2 text-start outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const CHEVRON: &str = "text-muted-foreground size-3.5 shrink-0 transition-transform duration-200 motion-reduce:transition-none";

const FIGURES: &str = "grid grid-cols-3 gap-2 px-2 pt-1 pb-3 sm:ps-16";

const NOT_OUT: &str = "Not out yet";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Impact {
    Low,
    Medium,
    High,
}

impl Impact {
    fn level(self) -> usize {
        match self {
            Self::Low => 1,
            Self::Medium => 2,
            Self::High => 3,
        }
    }

    fn words(self) -> &'static str {
        match self {
            Self::Low => "Low impact",
            Self::Medium => "Medium impact",
            Self::High => "High impact",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Release {
    id: u32,
    day: &'static str,
    time: &'static str,
    title: &'static str,
    region: &'static str,
    impact: Impact,
    previous: &'static str,
    expected: &'static str,
    actual: Option<&'static str>,
}

const DAYS: [&str; 3] = ["Today", "Tomorrow", "Friday"];

const RELEASES: [Release; 7] = [
    Release {
        id: 1,
        day: "Today",
        time: "08:30",
        title: "Consumer prices",
        region: "Northern Union",
        impact: Impact::High,
        previous: "2.6%",
        expected: "2.5%",
        actual: Some("2.4%"),
    },
    Release {
        id: 2,
        day: "Today",
        time: "10:00",
        title: "Factory orders",
        region: "Westmark",
        impact: Impact::Medium,
        previous: "0.3%",
        expected: "0.5%",
        actual: None,
    },
    Release {
        id: 3,
        day: "Today",
        time: "14:00",
        title: "Crude stockpiles",
        region: "Westmark",
        impact: Impact::Low,
        previous: "1.9M",
        expected: "1.2M",
        actual: None,
    },
    Release {
        id: 4,
        day: "Tomorrow",
        time: "09:00",
        title: "Central bank rate decision",
        region: "Northern Union",
        impact: Impact::High,
        previous: "3.25%",
        expected: "3.00%",
        actual: None,
    },
    Release {
        id: 5,
        day: "Tomorrow",
        time: "11:30",
        title: "Retail sales",
        region: "Southport",
        impact: Impact::Medium,
        previous: "0.8%",
        expected: "0.4%",
        actual: None,
    },
    Release {
        id: 6,
        day: "Friday",
        time: "08:30",
        title: "New jobs",
        region: "Westmark",
        impact: Impact::High,
        previous: "142K",
        expected: "155K",
        actual: None,
    },
    Release {
        id: 7,
        day: "Friday",
        time: "10:00",
        title: "Consumer mood survey",
        region: "Southport",
        impact: Impact::Low,
        previous: "71.8",
        expected: "72.5",
        actual: None,
    },
];

fn impact_segments() -> Vec<Segment> {
    vec![
        Segment::new("1", "All"),
        Segment::new("2", "Medium up"),
        Segment::new("3", "High only"),
    ]
}

fn releases_on(day: &str, least: &str) -> Vec<Release> {
    let least = least.parse::<usize>().unwrap_or(1);
    RELEASES
        .into_iter()
        .filter(|release| {
            let is_same_day = release.day == day;
            let is_heavy_enough = release.impact.level() >= least;
            is_same_day && is_heavy_enough
        })
        .collect()
}

fn toggled(known: &[u32], id: u32) -> Vec<u32> {
    let mut next = known.to_vec();
    if next.contains(&id) {
        next.retain(|other| *other != id);
    } else {
        next.push(id);
    }
    next
}

fn bar_class_of(place: usize, level: usize) -> &'static str {
    if place > level {
        return "bg-foreground/15 w-1 rounded-full";
    }
    if level == 3 {
        return "bg-destructive w-1 rounded-full";
    }
    if level == 2 {
        return "bg-warning w-1 rounded-full";
    }
    "bg-foreground/50 w-1 rounded-full"
}

fn bar_style_of(place: usize) -> String {
    let height = 4 + place * 3;
    format!("height:{height}px")
}

fn chevron_class_of(is_open: bool) -> String {
    if is_open {
        return cn(&[CHEVRON, "rotate-180"]);
    }
    CHEVRON.to_string()
}

fn reminder_label_of(is_on: bool, release: &Release) -> String {
    let title = release.title;
    if is_on {
        return format!("Stop the reminder for {title}");
    }
    format!("Remind me before {title}")
}

fn reminder_spoken_of(is_on: bool, release: &Release) -> String {
    let title = release.title;
    if is_on {
        return format!("Reminder set 10 minutes before {title}");
    }
    format!("Reminder removed for {title}")
}

fn count_words_of(count: usize) -> String {
    if count == 0 {
        return "No reminders set".to_string();
    }
    if count == 1 {
        return "1 reminder, 10 minutes before".to_string();
    }
    format!("{count} reminders, 10 minutes before each")
}

#[component]
fn ImpactMark(impact: Impact) -> Element {
    rsx! {
        span {
            role: "img",
            "aria-label": impact.words(),
            title: impact.words(),
            class: "flex h-3.5 shrink-0 items-end gap-0.5",
            for place in 1..=3_usize {
                span { key: "{place}", class: bar_class_of(place, impact.level()), style: bar_style_of(place) }
            }
        }
    }
}

#[component]
fn ReleaseFigure(label: &'static str, value: &'static str) -> Element {
    rsx! {
        div {
            dt { class: "text-muted-foreground text-xs", "{label}" }
            dd { class: "text-[13px] font-medium tabular-nums", "{value}" }
        }
    }
}

#[component]
fn ReleaseRow(
    release: Release,
    is_open: bool,
    is_reminded: bool,
    on_toggle: EventHandler<u32>,
    on_remind: EventHandler<u32>,
) -> Element {
    let is_out = release.actual.is_some();
    rsx! {
        li {
            div { class: "flex items-center gap-1",
                button {
                    r#type: "button",
                    "aria-expanded": "{is_open}",
                    class: ROW_BUTTON,
                    onclick: move |_| on_toggle.call(release.id),
                    span { class: "text-muted-foreground w-10 shrink-0 text-xs tabular-nums", "{release.time}" }
                    ImpactMark { impact: release.impact }
                    span { class: "flex min-w-0 flex-1 flex-col",
                        span { class: "truncate text-[13px] font-medium", "{release.title}" }
                        span { class: "text-muted-foreground truncate text-xs", "{release.region}" }
                    }
                    if let Some(actual) = release.actual {
                        span { class: "text-[13px] font-medium tabular-nums", "{actual}" }
                    }
                    ChevronDownIcon { class: chevron_class_of(is_open) }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    disabled: is_out,
                    aria_pressed: is_reminded,
                    aria_label: reminder_label_of(is_reminded, &release),
                    onclick: move |_| on_remind.call(release.id),
                    if is_reminded {
                        BellIcon { class: "text-primary size-3.5" }
                    } else {
                        BellOffIcon { class: "text-muted-foreground size-3.5" }
                    }
                }
            }
            AnimatedSize {
                if is_open {
                    dl { class: FIGURES,
                        ReleaseFigure { label: "Previous", value: release.previous }
                        ReleaseFigure { label: "Expected", value: release.expected }
                        ReleaseFigure { label: "Actual", value: release.actual.unwrap_or(NOT_OUT) }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Trading17() -> Element {
    let mut least = use_signal(|| "1".to_string());
    let mut open = use_signal(|| vec![1_u32]);
    let mut reminders = use_signal(|| vec![4_u32]);
    let mut spoken = use_signal(String::new);
    let remind = move |id: u32| {
        let next = toggled(&reminders.peek(), id);
        let is_on = next.contains(&id);
        reminders.set(next);
        let release = RELEASES.into_iter().find(|release| release.id == id);
        if let Some(release) = release {
            spoken.set(reminder_spoken_of(is_on, &release));
        }
    };
    let toggle = move |id: u32| {
        let next = toggled(&open.peek(), id);
        open.set(next);
    };
    rsx! {
        Panel {
            title: "Economic calendar",
            note: ILLUSTRATIVE,
            class: "max-w-lg",
            div { class: "px-4 pb-2",
                Segments {
                    value: least(),
                    segments: impact_segments(),
                    label: "Smallest impact shown",
                    class: "w-full",
                    on_value_change: move |id: String| least.set(id),
                }
            }
            for day in DAYS {
                section { key: "{day}", "aria-label": day, class: "px-2 pt-2",
                    h4 { class: "text-muted-foreground px-2 pb-1 text-xs font-medium", "{day}" }
                    ul { class: "flex flex-col",
                        for release in releases_on(day, &least.read()) {
                            ReleaseRow {
                                key: "{release.id}",
                                release,
                                is_open: open.read().contains(&release.id),
                                is_reminded: reminders.read().contains(&release.id),
                                on_toggle: toggle,
                                on_remind: remind,
                            }
                        }
                        if releases_on(day, &least.read()).is_empty() {
                            li { class: "text-muted-foreground px-2 py-3 text-[13px]", "Nothing this heavy planned" }
                        }
                    }
                }
            }
            p { class: "text-muted-foreground flex items-center gap-2 px-4 py-3 text-xs",
                CalendarIcon { class: "size-3.5" }
                {count_words_of(reminders.read().len())}
            }
            LiveRegion { message: spoken() }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

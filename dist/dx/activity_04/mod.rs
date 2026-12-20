use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PauseIcon, PlayIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_layout_slide, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::progress::number_text;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use self::parts::glyphs::PersonAvatar;
use self::parts::motion_parts::{ENTER, RollingCount, height_presence_of};
use self::parts::people::{Person, person_of};
use self::parts::time::{duration_label_of, relative_time_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Range {
    Today,
    Week,
}

/// Whether someone's timer runs now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TimerState {
    Tracking,
    Paused,
    Away,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct WorkEntry {
    person_id: &'static str,
    task_key: &'static str,
    task_title: &'static str,
    minutes: usize,
    last_at: &'static str,
}

/// A row as it draws: its entry, and the longest entry of its range, which
/// fills its bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct WorkRowData {
    entry: WorkEntry,
    longest: usize,
}

const TODAY: [WorkEntry; 4] = [
    WorkEntry {
        person_id: "leo",
        task_key: "MOS-214",
        task_title: "Export invoices as CSV",
        minutes: 185,
        last_at: "2026-11-05T10:58:00",
    },
    WorkEntry {
        person_id: "sana",
        task_key: "MOS-217",
        task_title: "Filters on the quarterly report",
        minutes: 140,
        last_at: "2026-11-05T10:31:00",
    },
    WorkEntry {
        person_id: "tomas",
        task_key: "MOS-209",
        task_title: "Review the refund flow copy",
        minutes: 95,
        last_at: "2026-11-05T10:56:00",
    },
    WorkEntry {
        person_id: "mei",
        task_key: "MOS-201",
        task_title: "Onboarding checklist emails",
        minutes: 50,
        last_at: "2026-11-05T09:20:00",
    },
];

const WEEK: [WorkEntry; 6] = [
    WorkEntry {
        person_id: "leo",
        task_key: "MOS-214",
        task_title: "Export invoices as CSV",
        minutes: 640,
        last_at: "2026-11-05T10:58:00",
    },
    WorkEntry {
        person_id: "sana",
        task_key: "MOS-217",
        task_title: "Filters on the quarterly report",
        minutes: 515,
        last_at: "2026-11-05T10:31:00",
    },
    WorkEntry {
        person_id: "mei",
        task_key: "MOS-201",
        task_title: "Onboarding checklist emails",
        minutes: 410,
        last_at: "2026-11-05T09:20:00",
    },
    WorkEntry {
        person_id: "tomas",
        task_key: "MOS-209",
        task_title: "Review the refund flow copy",
        minutes: 330,
        last_at: "2026-11-05T10:56:00",
    },
    WorkEntry {
        person_id: "jonah",
        task_key: "MOS-198",
        task_title: "Archive old workspaces",
        minutes: 260,
        last_at: "2026-11-04T17:45:00",
    },
    WorkEntry {
        person_id: "amara",
        task_key: "MOS-205",
        task_title: "Billing settings layout",
        minutes: 220,
        last_at: "2026-11-03T15:10:00",
    },
];

const BADGE_TRACKING: &str = "bg-card text-success-foreground ring-card absolute -end-0.5 -bottom-0.5 flex size-3.5 items-center justify-center rounded-full ring-2";

const BADGE_PAUSED: &str = "bg-card text-warning-foreground ring-card absolute -end-0.5 -bottom-0.5 flex size-3.5 items-center justify-center rounded-full ring-2";

const BAR: &str = "bg-primary block h-full w-full origin-left rounded-full transition-transform duration-300 ease-(--ease-out-strong)";

const BADGE_STROKE: f64 = 2.5;

fn entries_of(range: Range) -> &'static [WorkEntry] {
    match range {
        Range::Today => &TODAY,
        Range::Week => &WEEK,
    }
}

fn total_label_of(range: Range) -> &'static str {
    match range {
        Range::Today => "tracked today",
        Range::Week => "tracked this week",
    }
}

fn range_value_of(range: Range) -> &'static str {
    match range {
        Range::Today => "today",
        Range::Week => "week",
    }
}

fn range_of(value: &str) -> Option<Range> {
    match value {
        "today" => Some(Range::Today),
        "week" => Some(Range::Week),
        _ => None,
    }
}

fn total_of(entries: &[WorkEntry]) -> usize {
    let minutes = entries.iter().map(|entry| entry.minutes);
    minutes.sum()
}

fn longest_of(entries: &[WorkEntry]) -> usize {
    let minutes = entries.iter().map(|entry| entry.minutes);
    let longest = minutes.max().unwrap_or(0);
    longest.max(1)
}

fn tracking_of(person_id: &str) -> TimerState {
    match person_id {
        "leo" => TimerState::Tracking,
        "tomas" => TimerState::Tracking,
        "sana" => TimerState::Paused,
        _ => TimerState::Away,
    }
}

fn tracking_label_of(tracking: TimerState) -> &'static str {
    match tracking {
        TimerState::Tracking => "tracking time now",
        TimerState::Paused => "timer paused",
        TimerState::Away => "not tracking",
    }
}

fn row_key_of(entry: &WorkEntry) -> String {
    let person_id = entry.person_id;
    let task_key = entry.task_key;
    format!("{person_id}-{task_key}")
}

fn rows_of(range: Range) -> Vec<WorkRowData> {
    let entries = entries_of(range);
    let longest = longest_of(entries);
    let rows = entries.iter().map(|entry| WorkRowData {
        entry: *entry,
        longest,
    });
    rows.collect()
}

fn bar_style_of(row: WorkRowData) -> String {
    let share = row.entry.minutes as f64 / row.longest as f64;
    let share_text = number_text(share);
    format!("transform:scaleX({share_text})")
}

/// An avatar with a small badge while the person's timer runs or pauses.
#[component]
fn TrackingAvatar(person: Person, tracking: TimerState) -> Element {
    let is_tracking = tracking == TimerState::Tracking;
    let is_paused = tracking == TimerState::Paused;
    rsx! {
        span { class: "relative inline-flex shrink-0",
            PersonAvatar { person, class: "size-8 text-xs" }
            if is_tracking {
                span { class: BADGE_TRACKING,
                    PlayIcon { stroke_width: BADGE_STROKE, class: "size-2" }
                }
            }
            if is_paused {
                span { class: BADGE_PAUSED,
                    PauseIcon { stroke_width: BADGE_STROKE, class: "size-2" }
                }
            }
        }
    }
}

#[component]
fn WorkRow(row: WorkRowData, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let entry = row.entry;
    let person = person_of(entry.person_id);
    let tracking = tracking_of(entry.person_id);
    let tracking_label = tracking_label_of(tracking);
    let last_seen = relative_time_of(entry.last_at);
    let minutes_text = duration_label_of(entry.minutes);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |mounted| presence.on_mounted(mounted),
            div { class: "flex items-center gap-3 py-2",
                TrackingAvatar { person, tracking }
                div { class: "min-w-0 flex-1",
                    p { class: "truncate text-[13px] font-medium",
                        "{person.name}"
                        span { class: "sr-only", ", {tracking_label}" }
                    }
                    p { class: "text-muted-foreground truncate text-xs",
                        span { class: "tabular-nums", "{entry.task_key}" }
                        " {entry.task_title} · {last_seen}"
                    }
                }
                div { class: "flex w-20 shrink-0 flex-col items-end gap-1.5",
                    RollingCount {
                        value: entry.minutes,
                        text: minutes_text,
                        class: "text-[13px] font-medium",
                    }
                    span {
                        "aria-hidden": "true",
                        class: "bg-foreground/[0.06] block h-1 w-full overflow-hidden rounded-full",
                        span { style: bar_style_of(row), class: BAR }
                    }
                }
            }
        }
    }
}

/// Who tracked time on what, today or this week: rows slide to their new
/// order, figures roll and bars grow as the range changes.
#[component]
pub fn Activity04() -> Element {
    let mut range = use_signal(|| Range::Today);
    let current = range();
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let motion = height_presence_of(reduce);
    let range_value = range_value_of(current);
    let slide = use_layout_slide();
    // Measures the rows before the list below changes the page.
    slide.follow(range_value, &ENTER, reduce);
    let rows = rows_of(current);
    let list = use_presence_list(
        &rows,
        |row: &WorkRowData| row_key_of(&row.entry),
        PresenceMode::Sync,
    );
    let work_rows = list.rows();
    let entries = entries_of(current);
    let total = total_of(entries);
    let total_text = duration_label_of(total);
    let total_label = total_label_of(current);
    rsx! {
        section { aria_label: "Team activity", class: "w-full max-w-md",
            header { class: "flex flex-wrap items-start justify-between gap-3",
                div {
                    h3 { class: "text-sm font-medium", "Team activity" }
                    p { class: "text-muted-foreground mt-0.5 text-xs",
                        RollingCount {
                            value: total,
                            text: total_text,
                            class: "text-foreground font-medium",
                        }
                        " {total_label}"
                    }
                }
                Tabs {
                    value: range_value.to_string(),
                    on_value_change: move |value: String| {
                        if let Some(next) = range_of(&value) {
                            range.set(next);
                        }
                    },
                    TabsList {
                        variant: TabsListVariant::Segmented,
                        aria_label: "Range",
                        TabsTab { value: "today", "Today" }
                        TabsTab { value: "week", "This week" }
                    }
                }
            }
            ul {
                class: "mt-2",
                "data-ndekoui-slide": slide.mark(),
                onmounted: move |mounted| slide.on_mounted(mounted),
                for row in work_rows {
                    WorkRow {
                        key: "{row.key}",
                        row: row.item,
                        presence: row.presence,
                        motion,
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

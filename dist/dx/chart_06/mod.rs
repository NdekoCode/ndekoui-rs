use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use self::parts::chart_card::ChartCard;
use self::parts::data_table::{DataRow, DataTable};
use self::parts::demo::{WalkOptions, walk_steps};
use self::parts::format::{js_number, js_round, px_of};
use self::parts::scale::{clamp, clamp_index, positions_to};
use self::parts::use_chart_demo::use_chart_demo;
use self::parts::use_step_drag::{Placement, use_step_drag};
use crate::components::motion_number::MotionNumber;
use crate::components::motion_word_roll::WordRoll;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::demonstration::hold;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::chat_motion::Swap;

/// A goal and its progress at each period, as a share of the goal: 1 is the goal met, 1.12 is 12%
/// past it.
#[derive(PartialEq)]
struct GoalTrack {
    id: &'static str,
    name: &'static str,
    progress: [f64; 12],
}

/// One pixel is one point of progress: the track ends at the goal, and what goes past it sticks out above.
const GOAL_PX: f64 = 100.0;

const OVER_ROOM_PX: f64 = 28.0;

const GAP_PX: f64 = 2.0;

/// Room above the goal for the bar to give a little when it reaches it.
const RUBBER_PX: f64 = 3.0;

const BAR_HEIGHT: f64 = GOAL_PX + GAP_PX + OVER_ROOM_PX;

const HOLD_HEIGHT: f64 = GOAL_PX + RUBBER_PX;

const THUMB: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

const SCRUBBER: &str = "bg-foreground/[0.05] focus-visible:ring-ring/25 @container relative flex h-8 touch-pan-y items-center rounded-lg outline-none select-none focus-visible:ring-[3px]";

const PERIOD: &str = "pointer-events-none relative min-w-0 flex-1 text-center text-[11px] transition-colors duration-150";

const BAR: &str =
    "bg-primary absolute inset-x-0 bottom-0 transition-[transform,border-radius] duration-300";

const OVER_BAR: &str = "bg-warning absolute inset-0 rounded-t-[4px] transition-transform duration-300 ease-(--ease-out-strong)";

const TITLE: &str = "Goals for the year";

const PERIOD_LABEL: &str = "Month";

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

static GOALS: [GoalTrack; 4] = [
    GoalTrack {
        id: "revenue",
        name: "Revenue",
        progress: [
            0.06, 0.13, 0.21, 0.3, 0.39, 0.49, 0.58, 0.68, 0.79, 0.91, 1.0, 1.12,
        ],
    },
    GoalTrack {
        id: "customers",
        name: "New signups",
        progress: [
            0.09, 0.19, 0.3, 0.42, 0.55, 0.67, 0.78, 0.9, 1.04, 1.17, 1.26, 1.31,
        ],
    },
    GoalTrack {
        id: "retention",
        name: "Renewals",
        progress: [
            0.08, 0.15, 0.22, 0.3, 0.37, 0.45, 0.52, 0.6, 0.67, 0.75, 0.82, 0.89,
        ],
    },
    GoalTrack {
        id: "support",
        name: "Help articles",
        progress: [
            0.07, 0.16, 0.24, 0.31, 0.4, 0.48, 0.59, 0.66, 0.74, 0.83, 0.94, 1.0,
        ],
    },
];

const SEPTEMBER: usize = 8;

const DECEMBER: usize = 11;

const JUNE: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Standing {
    Under,
    Met,
    Over,
}

fn standing_of(percent: f64) -> Standing {
    if percent > 100.0 {
        return Standing::Over;
    }
    if percent == 100.0 {
        return Standing::Met;
    }
    Standing::Under
}

fn standing_key_of(standing: Standing) -> &'static str {
    match standing {
        Standing::Under => "under",
        Standing::Met => "met",
        Standing::Over => "over",
    }
}

fn percent_at(goal: &GoalTrack, period_index: usize) -> f64 {
    let share = goal.progress.get(period_index).copied().unwrap_or(0.0);
    js_round(share * 100.0)
}

fn percent_text_at(goal: &GoalTrack, period_index: usize) -> String {
    let percent = percent_at(goal, period_index);
    let text = js_number(percent);
    format!("{text}%")
}

/// A bar that arrives at its goal goes a few pixels past it and comes back, like something that
/// meets resistance: the one place where an easing overshoots, and it is cut at `RUBBER_PX`.
fn arrival_of(standing: Standing) -> &'static str {
    if standing == Standing::Under {
        return "ease-(--ease-out-strong)";
    }
    "ease-[cubic-bezier(0.3,1.5,0.6,1)]"
}

/// Once a bar is past its goal its top is a joint, not its end: the part above carries the rounded end.
fn cap_of(standing: Standing) -> &'static str {
    if standing == Standing::Over {
        return "rounded-t-none";
    }
    "rounded-t-[4px]"
}

/// The part past the goal waits for the bar to reach the goal, then breaks through.
fn breakthrough_of(standing: Standing) -> &'static str {
    if standing == Standing::Over {
        return "delay-150";
    }
    "delay-0"
}

fn cursor_of(is_dragging: bool) -> &'static str {
    if is_dragging {
        return "cursor-grabbing";
    }
    "cursor-grab"
}

/// A narrow scrubber writes each period by its first letter, as month scales do: J F M A.
fn initial_of(period: &str) -> String {
    period.chars().take(1).collect()
}

fn period_tone_of(is_current: bool) -> &'static str {
    if is_current {
        return "text-foreground font-medium";
    }
    "text-muted-foreground"
}

fn reached_count_of(percents: &[f64]) -> usize {
    percents.iter().filter(|percent| **percent >= 100.0).count()
}

fn sentence_of(period: &str, reached_count: usize, goal_count: usize) -> String {
    format!("By {period}, {reached_count} of {goal_count} goals reached")
}

/// Every sentence the scrubber can show. Given to the roll, its line keeps the widest one, so the
/// month and the count roll on each step without the width being animated frame by frame.
fn sentences_of(periods: &[&str], goal_count: usize) -> Vec<String> {
    let mut sentences = Vec::new();
    for period in periods {
        for reached in 0..=goal_count {
            let sentence = sentence_of(period, reached, goal_count);
            sentences.push(sentence);
        }
    }
    sentences
}

/// A goal as a figure over a bar that fills to the goal, then breaks through it in warning colour.
#[component]
fn GoalColumn(goal: &'static GoalTrack, percent: f64) -> Element {
    let standing = standing_of(percent);
    let reached = clamp(percent, 0.0, 100.0);
    let hidden_percent = js_number(100.0 - reached);
    let past_goal = percent - 100.0;
    let over_px = clamp(past_goal, 0.0, OVER_ROOM_PX);
    let hidden_over_px = js_number(OVER_ROOM_PX - over_px);
    let bar_classes = cn(&[BAR, arrival_of(standing), cap_of(standing)]);
    let over_classes = cn(&[OVER_BAR, breakthrough_of(standing)]);
    let bar_height = px_of(BAR_HEIGHT);
    let goal_height = px_of(GOAL_PX);
    let hold_height = px_of(HOLD_HEIGHT);
    let over_room = px_of(OVER_ROOM_PX);
    rsx! {
        li { class: "flex min-w-0 flex-col items-center gap-1.5",
            span { class: "sr-only", "{goal.name}" }
            MotionNumber {
                value: percent,
                suffix: "%",
                class: "text-base leading-6 font-semibold @xs:text-xl @xs:leading-7 @md:text-2xl",
            }
            span { class: "flex h-5 items-center",
                Swap { swap_key: standing_key_of(standing),
                    if standing == Standing::Over {
                        Badge { variant: BadgeVariant::Warning,
                            span { "aria-hidden": "true", class: "@xs:hidden", "Over" }
                            span { class: "sr-only @xs:not-sr-only", "Over goal" }
                        }
                    }
                    if standing == Standing::Met {
                        Badge { variant: BadgeVariant::Success,
                            span { "aria-hidden": "true", class: "@xs:hidden", "Met" }
                            span { class: "sr-only @xs:not-sr-only", "Goal met" }
                        }
                    }
                }
            }
            span {
                "aria-hidden": "true",
                class: "relative w-6",
                style: "height:{bar_height}",
                span {
                    class: "bg-foreground/[0.05] absolute inset-x-0 bottom-0 rounded-t-[4px]",
                    style: "height:{goal_height}",
                }
                span {
                    class: "absolute inset-x-0 bottom-0 overflow-hidden",
                    style: "height:{hold_height}",
                    span {
                        class: "{bar_classes}",
                        style: "height:{goal_height};transform:translateY({hidden_percent}%)",
                    }
                }
                span {
                    class: "absolute inset-x-0 top-0 overflow-hidden",
                    style: "height:{over_room}",
                    span {
                        class: "{over_classes}",
                        style: "transform:translateY({hidden_over_px}px)",
                    }
                }
            }
            span {
                "aria-hidden": "true",
                class: "text-muted-foreground w-full text-center text-[11px] leading-4 text-balance @xs:text-xs",
                "{goal.name}"
            }
        }
    }
}

/// A slider with one stop per period: the thumb catches on each, and keeps going when it is flicked.
#[component]
fn PeriodScrubber(index: usize, on_index_change: Callback<usize>) -> Element {
    let count = MONTHS.len().max(1);
    let drag = use_step_drag(count, index, on_index_change, Placement::Columns);
    let column_share = 100.0 / count as f64;
    let offset = js_number(index as f64 * column_share);
    let width = js_number(column_share);
    let classes = cn(&[SCRUBBER, cursor_of(drag.is_dragging())]);
    let value_text = MONTHS.get(index).copied().unwrap_or_default();
    let thumb_classes = cn(&["block size-full rounded-md", THUMB]);
    let value_max = count - 1;
    rsx! {
        div {
            role: "slider",
            tabindex: "0",
            "aria-label": PERIOD_LABEL,
            "aria-orientation": "horizontal",
            "aria-valuemin": "0",
            "aria-valuemax": "{value_max}",
            "aria-valuenow": "{index}",
            "aria-valuetext": value_text,
            class: "{classes}",
            onmounted: move |event| drag.mount(event),
            onpointerdown: move |event| drag.start_drag(event),
            onpointermove: move |event| drag.drag(event),
            onpointerup: move |_| drag.end_drag(),
            onpointercancel: move |_| drag.cancel_drag(),
            onkeydown: move |event| drag.press_key(event),
            span {
                "aria-hidden": "true",
                class: "pointer-events-none absolute inset-y-0.5 left-0 p-px transition-transform duration-150 ease-(--ease-out-strong)",
                style: "width:{width}cqw;transform:translateX({offset}cqw)",
                span { class: "{thumb_classes}" }
            }
            for (period_index, period) in MONTHS.iter().enumerate() {
                span {
                    key: "{period_index}-{period}",
                    "aria-hidden": "true",
                    class: cn(&[PERIOD, period_tone_of(period_index == index)]),
                    span { class: "@xs:hidden", {initial_of(period)} }
                    span { class: "hidden @xs:inline", "{period}" }
                }
            }
        }
    }
}

/// How far each goal of the year has come, month by month: a scrubber moves through the months,
/// figures roll, bars fill, and a bar that passes its goal breaks through in warning colour.
#[component]
fn GoalNumerals(period_index: usize, on_period_index_change: Callback<usize>) -> Element {
    let last_index = MONTHS.len().saturating_sub(1);
    let index = clamp_index(period_index, 0, last_index);
    let period = MONTHS.get(index).copied().unwrap_or_default();
    let percents: Vec<f64> = GOALS.iter().map(|goal| percent_at(goal, index)).collect();
    let reached_count = reached_count_of(&percents);
    let sentence = sentence_of(period, reached_count, GOALS.len());
    let sentences = sentences_of(&MONTHS, GOALS.len());
    let readings: Vec<String> = GOALS
        .iter()
        .map(|goal| {
            let percent = percent_text_at(goal, index);
            format!("{} {percent}", goal.name)
        })
        .collect();
    let reading_list = readings.join(", ");
    let summary = format!("Progress by {period}: {reading_list}.");
    let goal_count = GOALS.len();
    let rows: Vec<DataRow> = MONTHS
        .iter()
        .enumerate()
        .map(|(row_index, label)| DataRow {
            id: format!("{row_index}-{label}"),
            label: label.to_string(),
            cells: GOALS
                .iter()
                .map(|goal| percent_text_at(goal, row_index))
                .collect(),
        })
        .collect();
    let mut columns = vec![PERIOD_LABEL.to_string()];
    columns.extend(GOALS.iter().map(|goal| goal.name.to_string()));
    rsx! {
        ChartCard {
            title: TITLE,
            note: "Illustrative",
            summary,
            class: "w-full",
            p { class: "text-muted-foreground text-sm",
                WordRoll { text: sentence, labels: sentences, value: index as f64 }
            }
            ul {
                class: "grid gap-2",
                style: "grid-template-columns:repeat({goal_count}, minmax(0, 1fr))",
                for (goal_index, goal) in GOALS.iter().enumerate() {
                    GoalColumn {
                        key: "{goal.id}",
                        goal,
                        percent: percents.get(goal_index).copied().unwrap_or(0.0),
                    }
                }
            }
            PeriodScrubber { index, on_index_change: on_period_index_change }
            DataTable { caption: TITLE, columns, rows }
        }
    }
}

/// Four goals of a year as rolling percentages over bars that break through their goal. The
/// demonstration scrubs to December, back to June, then to September.
#[component]
pub fn Chart06() -> Element {
    let mut period_index = use_signal(|| SEPTEMBER);
    let set_period = move |index: usize| period_index.set(index);
    let to_year_end = positions_to(SEPTEMBER, DECEMBER);
    let back_to_june = positions_to(DECEMBER, JUNE);
    let to_september = positions_to(JUNE, SEPTEMBER);
    let year_end_walk = WalkOptions {
        start_after: 1500,
        step_ms: 620,
    };
    let june_walk = WalkOptions {
        start_after: 2200,
        step_ms: 130,
    };
    let september_walk = WalkOptions {
        start_after: 1600,
        step_ms: 420,
    };
    let mut steps = walk_steps(&to_year_end, set_period, year_end_walk);
    steps.extend(walk_steps(&back_to_june, set_period, june_walk));
    steps.extend(walk_steps(&to_september, set_period, september_walk));
    steps.push(AutoplayStep::new(1200.0, hold));
    let options = AutoplayOptions::new()
        .loop_after(1800.0)
        .on_reset(move || period_index.set(SEPTEMBER));
    let (demo, kept) = use_chart_demo(steps, options);
    let change_period = use_callback(set_period);
    rsx! {
        div {
            class: "flex min-h-[23.5rem] w-full max-w-[26rem]",
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            GoalNumerals {
                period_index: period_index(),
                on_period_index_change: change_period,
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

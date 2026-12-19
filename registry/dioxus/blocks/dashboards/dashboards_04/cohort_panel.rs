use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::chip::Chip;

use super::cohort_model::{
    COHORT_ROWS, Cohort, Selection, WEEK_AVERAGES, cell_of, format_count, percent_of, week_label_of,
};
use super::data::WEEK_COUNT;

const EASE_OUT: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const FADE_IN: Transition = Transition::tween(0.2, EASE_OUT);

const FADE_OUT: Transition = Transition::tween(0.12, EASE_OUT);

const HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const CURVE_FADE: PresenceMotion = PresenceMotion {
    initial: HIDDEN,
    animate: SHOWN,
    exit: HIDDEN,
    transition: FADE_IN,
    delay: 0.0,
    exit_transition: FADE_OUT,
    exit_delay: 0.0,
};

const BAR: &str = "absolute inset-x-0 bottom-0 rounded-[3px] transition-colors duration-150";

#[derive(Clone, PartialEq)]
struct Comparison {
    label: String,
    color: &'static str,
}

fn comparison_of(delta_points: i32, week: usize) -> Comparison {
    if week == 0 {
        return Comparison {
            label: "Every cohort starts at 100%".to_string(),
            color: "var(--muted-foreground)",
        };
    }
    let average_name = format!("the week {week} average");
    if delta_points > 0 {
        return Comparison {
            label: format!("{delta_points} pts above {average_name}"),
            color: "var(--success)",
        };
    }
    if delta_points < 0 {
        let gap = delta_points.abs();
        return Comparison {
            label: format!("{gap} pts below {average_name}"),
            color: "var(--warning)",
        };
    }
    Comparison {
        label: format!("Level with {average_name}"),
        color: "var(--muted-foreground)",
    }
}

/// How the selected cell compares with the average of every cohort that reached its week.
fn comparison_at(selection: Selection) -> Comparison {
    let (_, cell) = cell_of(selection);
    let average = WEEK_AVERAGES[selection.week];
    let percent = percent_of(cell.rate);
    let average_percent = percent_of(average.rate);
    let delta_points = percent - average_percent;
    comparison_of(delta_points, selection.week)
}

fn bar_tone_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "bg-primary";
    }
    "bg-foreground/12"
}

fn height_of(rate: f64) -> String {
    let percent = rate * 100.0;
    format!("{percent}%")
}

fn curve_key_of(selection: &Selection) -> &'static str {
    let cohort = &COHORT_ROWS[selection.cohort_index];
    cohort.id
}

/// One week of the curve: the cohort as a bar and the average as a line, or a dashed stub.
#[component]
fn Bar(cohort: &'static Cohort, week: usize, selected_week: usize) -> Element {
    let Some(cell) = cohort.cells.get(week).copied() else {
        return rsx! {
            span { class: "hairline-border border-foreground/15 h-2 flex-1 rounded-[3px] border-dashed" }
        };
    };
    let average = WEEK_AVERAGES[week];
    let bar_height = height_of(cell.rate);
    let bar_style = format!("height:{bar_height}");
    let line_bottom = height_of(average.rate);
    let line_style = format!("bottom:{line_bottom}");
    let is_selected = selected_week == week;
    let tone = bar_tone_of(is_selected);
    let bar_class = cn(&[BAR, tone]);
    rsx! {
        span { class: "relative h-full flex-1",
            span { style: "{bar_style}", class: bar_class }
            span {
                style: "{line_style}",
                class: "bg-foreground/60 absolute -inset-x-0.5 h-0.5 rounded-full",
            }
        }
    }
}

/// The selected cohort week by week, each bar against the average of every cohort that reached
/// that week.
#[component]
fn CohortCurve(cohort: &'static Cohort, selected_week: usize) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1.5",
            div { "aria-hidden": "true", class: "flex h-24 items-end gap-1.5",
                for week in 0..WEEK_COUNT {
                    Bar {
                        key: "{week}",
                        cohort,
                        week,
                        selected_week,
                    }
                }
            }
            div {
                "aria-hidden": "true",
                class: "text-muted-foreground flex gap-1.5 text-[11px] tabular-nums",
                for week in 0..WEEK_COUNT {
                    span { key: "{week}", class: "flex-1 text-center", "W{week}" }
                }
            }
        }
    }
}

/// One cohort's curve, fading in, at rest or fading out. The leaving curve keeps the selection it
/// last showed.
#[component]
fn CurveRow(shown: Selection, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, CURVE_FADE);
    let cohort = &COHORT_ROWS[shown.cohort_index];
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            CohortCurve { cohort, selected_week: shown.week }
        }
    }
}

/// The selected cell: its share, how it compares with the average, and its cohort week by week.
#[component]
pub fn CohortPanel(selection: Selection) -> Element {
    let (cohort, cell) = cell_of(selection);
    let comparison = comparison_at(selection);
    let percent = percent_of(cell.rate);
    let percent_value = f64::from(percent);
    let week_label = week_label_of(selection.week);
    let retained = format_count(cell.retained);
    let size = format_count(cohort.size);
    let curves = use_swap(&selection, curve_key_of);
    let rows = curves.rows();
    rsx! {
        div { class: "flex flex-col gap-5",
            div { class: "flex flex-col gap-1",
                p { class: "text-muted-foreground text-xs", "{cohort.label} cohort · {week_label}" }
                MotionNumber {
                    value: percent_value,
                    suffix: "%",
                    class: "text-3xl leading-9 font-semibold",
                }
                p { class: "text-muted-foreground text-[13px] text-pretty",
                    "{retained} of {size} customers still subscribed"
                }
            }
            Chip { color: comparison.color, class: "h-6 px-2 text-xs", "{comparison.label}" }
            div { class: "flex flex-col gap-2",
                p { class: "text-xs font-medium", "{cohort.label} week by week" }
                div { class: "relative",
                    for row in rows {
                        CurveRow {
                            key: "{row.key}",
                            shown: row.item,
                            presence: row.presence,
                        }
                    }
                }
                p { class: "text-muted-foreground text-xs text-pretty",
                    "Bars are this cohort, the line on each is the average of every cohort"
                }
            }
        }
    }
}

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{TrendingDownIcon, TrendingUpIcon};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::morph_button::MorphState;

use super::data::{CANDIDATE, CASE_COUNT, PRODUCTION, Target};
use super::session::{EvalState, PassRate, RunPhase, candidate_rate_of, production_rate};

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex min-w-0 flex-col gap-2 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const MUTED: &str = "text-muted-foreground";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Trend {
    Up,
    Down,
    Level,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Change {
    text: String,
    tone: &'static str,
    trend: Trend,
}

fn points_of(count: u64) -> String {
    if count == 1 {
        return "1 point".to_string();
    }
    format!("{count} points")
}

fn change_of(candidate: PassRate) -> Change {
    let production = production_rate();
    let candidate_percent = i64::from(candidate.percent);
    let production_percent = i64::from(production.percent);
    let difference = candidate_percent - production_percent;
    let distance = difference.unsigned_abs();
    let points = points_of(distance);
    if difference < 0 {
        return Change {
            text: format!("{points} under production"),
            tone: "text-warning-foreground",
            trend: Trend::Down,
        };
    }
    if difference > 0 {
        return Change {
            text: format!("{points} above production"),
            tone: "text-success-foreground",
            trend: Trend::Up,
        };
    }
    Change {
        text: "Level with production".to_string(),
        tone: MUTED,
        trend: Trend::Level,
    }
}

fn candidate_note_of(state: &EvalState, rate: PassRate) -> Change {
    if state.phase == RunPhase::Idle {
        return Change {
            text: "Not compared with production yet".to_string(),
            tone: MUTED,
            trend: Trend::Level,
        };
    }
    if state.phase == RunPhase::Running {
        return Change {
            text: format!("{} of {CASE_COUNT} cases run", state.landed),
            tone: MUTED,
            trend: Trend::Level,
        };
    }
    change_of(rate)
}

/// While the run counts its cases the note stays in place; it swaps when
/// its sentence changes.
fn note_key_of(state: &EvalState, note: &Change) -> String {
    if state.phase == RunPhase::Running {
        return "running".to_string();
    }
    note.text.clone()
}

fn production_note_of(is_replaced: bool) -> &'static str {
    if is_replaced {
        return "Kept for a rollback";
    }
    "Answers every conversation today"
}

fn badge_word_of(is_live: bool, resting_word: &'static str) -> &'static str {
    if is_live {
        return "Live";
    }
    resting_word
}

fn badge_variant_of(is_live: bool) -> BadgeVariant {
    if is_live {
        return BadgeVariant::Success;
    }
    BadgeVariant::Secondary
}

fn fill_of(percent: u32) -> String {
    let whole = f64::from(percent);
    let share = whole / 100.0;
    format!("transform:scaleX({share})")
}

/// The candidate's figure, once a case has landed.
fn shown_rate_of(landed: usize, rate: PassRate) -> Option<PassRate> {
    if landed == 0 {
        return None;
    }
    Some(rate)
}

fn percent_of(rate: Option<PassRate>) -> u32 {
    let Some(rate) = rate else {
        return 0;
    };
    rate.percent
}

fn passed_line_of(rate: Option<PassRate>) -> String {
    let Some(rate) = rate else {
        return String::new();
    };
    format!("{} of {} passed", rate.passed, rate.total)
}

fn trend_glyph_of(trend: Trend) -> Element {
    match trend {
        Trend::Up => rsx! {
            TrendingUpIcon { class: "size-3.5 shrink-0" }
        },
        Trend::Down => rsx! {
            TrendingDownIcon { class: "size-3.5 shrink-0" }
        },
        Trend::Level => rsx! {},
    }
}

#[component]
fn VersionCard(
    target: Target,
    #[props(!optional)] rate: Option<PassRate>,
    badge_word: &'static str,
    is_live: bool,
    children: Element,
) -> Element {
    let percent = percent_of(rate);
    let percent_value = f64::from(percent);
    let has_rate = rate.is_some();
    let passed_line = passed_line_of(rate);
    let badge_variant = badge_variant_of(is_live);
    let fill_style = fill_of(percent);
    let progress_label = format!("{} pass rate", target.label);

    rsx! {
        div { class: CARD,
            p { class: "flex flex-wrap items-center gap-x-2 gap-y-1",
                span { class: "text-[13px] font-medium", "{target.label}" }
                code { class: "text-muted-foreground font-mono text-xs", "{target.version}" }
                Badge {
                    variant: badge_variant,
                    class: "ms-auto transition-colors duration-300",
                    Swap { swap_key: badge_word, "{badge_word}" }
                }
            }
            div { class: "flex min-h-9 flex-wrap items-baseline gap-x-2",
                if has_rate {
                    MotionNumber {
                        value: percent_value,
                        suffix: "%",
                        class: "text-[28px] leading-9 font-semibold",
                    }
                    span { class: "text-muted-foreground text-xs tabular-nums", "{passed_line}" }
                }
                if !has_rate {
                    span { class: "text-muted-foreground text-xl leading-9 font-medium",
                        "Not run yet"
                    }
                }
            }
            div {
                role: "progressbar",
                "aria-label": progress_label,
                "aria-valuemin": "0",
                "aria-valuemax": "100",
                "aria-valuenow": "{percent}",
                class: "bg-foreground/[0.06] h-1.5 overflow-hidden rounded-full",
                div {
                    style: fill_style,
                    class: "bg-success h-full origin-left rounded-full transition-transform duration-500 ease-(--ease-out-strong)",
                }
            }
            div { class: "flex min-h-5 items-center text-xs", {children} }
        }
    }
}

/// The version in production and the candidate side by side, each with its
/// pass rate.
#[component]
pub fn Versions(state: EvalState) -> Element {
    let is_shipped = state.ship == MorphState::Done;
    let is_production_live = !is_shipped;
    let landed_rate = candidate_rate_of(&state);
    let candidate_rate = shown_rate_of(state.landed, landed_rate);
    let candidate_note = candidate_note_of(&state, landed_rate);
    let candidate_key = note_key_of(&state, &candidate_note);
    let candidate_class = cn(&[
        "tabular-nums transition-colors duration-200",
        candidate_note.tone,
    ]);
    let production_note = production_note_of(is_shipped);
    let production_badge = badge_word_of(is_production_live, "Previous");
    let candidate_badge = badge_word_of(is_shipped, "Candidate");

    rsx! {
        div { class: "grid grid-cols-1 gap-3 @md:grid-cols-2",
            VersionCard {
                target: PRODUCTION,
                rate: Some(production_rate()),
                badge_word: production_badge,
                is_live: is_production_live,
                span { class: "text-muted-foreground",
                    Swap { swap_key: production_note, "{production_note}" }
                }
            }
            VersionCard {
                target: CANDIDATE,
                rate: candidate_rate,
                badge_word: candidate_badge,
                is_live: is_shipped,
                span { class: candidate_class,
                    Swap { swap_key: candidate_key,
                        span { class: "flex items-center gap-1.5",
                            {trend_glyph_of(candidate_note.trend)}
                            "{candidate_note.text}"
                        }
                    }
                }
            }
        }
    }
}

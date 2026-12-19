use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{TrendingDownIcon, TrendingUpIcon};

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

fn trend_glyph_of(trend: Trend) -> AnyView {
    match trend {
        Trend::Up => view! { <TrendingUpIcon class="size-3.5 shrink-0" /> }.into_any(),
        Trend::Down => view! { <TrendingDownIcon class="size-3.5 shrink-0" /> }.into_any(),
        Trend::Level => ().into_any(),
    }
}

#[component]
fn VersionCard(
    target: Target,
    #[prop(into)] rate: Signal<Option<PassRate>>,
    #[prop(into)] badge_word: Signal<String>,
    #[prop(into)] is_live: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let percent = Signal::derive(move || percent_of(rate.get()));
    let percent_value = Signal::derive(move || f64::from(percent.get()));
    let percent_word = move || percent.get().to_string();
    let has_rate = move || rate.get().is_some();
    let passed_line = move || passed_line_of(rate.get());
    let badge_variant = Signal::derive(move || badge_variant_of(is_live.get()));
    let fill_style = move || fill_of(percent.get());
    let progress_label = format!("{} pass rate", target.label);

    view! {
        <div class=CARD>
            <p class="flex flex-wrap items-center gap-x-2 gap-y-1">
                <span class="text-[13px] font-medium">{target.label}</span>
                <code class="text-muted-foreground font-mono text-xs">{target.version}</code>
                <Badge variant=badge_variant class="ms-auto transition-colors duration-300">
                    <Swap swap_key=badge_word>{move || badge_word.get()}</Swap>
                </Badge>
            </p>
            <div class="flex min-h-9 flex-wrap items-baseline gap-x-2">
                <Show
                    when=has_rate
                    fallback=|| {
                        view! {
                            <span class="text-muted-foreground text-xl leading-9 font-medium">
                                "Not run yet"
                            </span>
                        }
                    }
                >
                    <MotionNumber
                        value=percent_value
                        suffix="%"
                        class="text-[28px] leading-9 font-semibold"
                    />
                    <span class="text-muted-foreground text-xs tabular-nums">{passed_line}</span>
                </Show>
            </div>
            <div
                role="progressbar"
                aria-label=progress_label
                aria-valuemin="0"
                aria-valuemax="100"
                aria-valuenow=percent_word
                class="bg-foreground/[0.06] h-1.5 overflow-hidden rounded-full"
            >
                <div
                    style=fill_style
                    class="bg-success h-full origin-left rounded-full transition-transform duration-500 ease-(--ease-out-strong)"
                ></div>
            </div>
            <div class="flex min-h-5 items-center text-xs">{children()}</div>
        </div>
    }
}

/// The version in production and the candidate side by side, each with its
/// pass rate.
#[component]
pub fn Versions(#[prop(into)] state: Signal<EvalState>) -> impl IntoView {
    let is_shipped = Memo::new(move |_| state.get().ship == MorphState::Done);
    let is_production_live = Signal::derive(move || !is_shipped.get());
    let landed_rate = Memo::new(move |_| candidate_rate_of(&state.get()));
    let candidate_rate = Signal::derive(move || {
        let landed = state.get().landed;
        shown_rate_of(landed, landed_rate.get())
    });
    let candidate_note = Memo::new(move |_| {
        let rate = landed_rate.get();
        candidate_note_of(&state.get(), rate)
    });
    let production_note = Signal::derive(move || production_note_of(is_shipped.get()).to_string());
    let production_badge = Signal::derive(move || {
        let is_live = is_production_live.get();
        badge_word_of(is_live, "Previous").to_string()
    });
    let candidate_badge = Signal::derive(move || {
        let is_live = is_shipped.get();
        badge_word_of(is_live, "Candidate").to_string()
    });
    let candidate_key = Signal::derive(move || {
        let current = state.get();
        candidate_note.with(|note| note_key_of(&current, note))
    });
    let candidate_class = move || {
        let tone = candidate_note.with(|note| note.tone);
        cn(&["tabular-nums transition-colors duration-200", tone])
    };
    let trend = move || candidate_note.with(|note| note.trend);
    let trend_glyph = move || trend_glyph_of(trend());
    let note_text = move || candidate_note.with(|note| note.text.clone());

    view! {
        <div class="grid grid-cols-1 gap-3 @md:grid-cols-2">
            <VersionCard
                target=PRODUCTION
                rate=Some(production_rate())
                badge_word=production_badge
                is_live=is_production_live
            >
                <span class="text-muted-foreground">
                    <Swap swap_key=production_note>{move || production_note.get()}</Swap>
                </span>
            </VersionCard>
            <VersionCard
                target=CANDIDATE
                rate=candidate_rate
                badge_word=candidate_badge
                is_live=is_shipped
            >
                <span class=candidate_class>
                    <Swap swap_key=candidate_key>
                        <span class="flex items-center gap-1.5">{trend_glyph} {note_text}</span>
                    </Swap>
                </span>
            </VersionCard>
        </div>
    }
}

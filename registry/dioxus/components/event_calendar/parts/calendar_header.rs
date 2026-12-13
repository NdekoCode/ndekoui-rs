//! The header of the calendar: today, previous and next, and the period on screen.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronLeftIcon, ChevronRightIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::calendar_time::Moment;
use super::navigation::{period_caption_of, period_key_of, period_title_of, period_unit_of};
use super::types::CalendarView;

const EASE_OUT: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const TITLE_SHIFT_PX: f64 = 6.0;

const TITLE_TRANSITION: Transition = Transition::tween(0.2, EASE_OUT);

const TITLE_EXIT: Transition = Transition::tween(0.1, EASE_OUT);

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: TITLE_TRANSITION,
    delay: 0.0,
    exit_transition: TITLE_EXIT,
    exit_delay: 0.0,
};

/// The title nudges towards the way the period moved, and fades only with reduced motion.
fn title_variants_of(direction: i64, should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    let offset = direction as f64 * TITLE_SHIFT_PX;
    PresenceMotion {
        initial: Target {
            opacity: Some(0.0),
            x: Some(offset),
            ..Target::NONE
        },
        animate: Target {
            opacity: Some(1.0),
            x: Some(0.0),
            ..Target::NONE
        },
        exit: Target {
            opacity: Some(0.0),
            x: Some(-offset),
            ..Target::NONE
        },
        ..FADE_VARIANTS
    }
}

/// The title of the period on screen, known by its view and period.
#[derive(Clone, PartialEq)]
struct PeriodTitle {
    key: String,
    full: String,
    short: String,
}

fn period_title_for(date: Moment, view: CalendarView) -> PeriodTitle {
    let (full, short) = period_title_of(date, view);
    let period_key = period_key_of(date, view);
    let key = format!("{}-{period_key}", view.name());
    PeriodTitle { key, full, short }
}

/// One title of the heading, entering and leaving its place.
#[component]
fn TitleRow(presence: PresenceRow, motion: PresenceMotion, title: PeriodTitle) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            aria_hidden: "true",
            class: "min-w-0 truncate",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            span { class: "@xl:hidden", "{title.short}" }
            span { class: "hidden @xl:inline", "{title.full}" }
        }
    }
}

/// The period on screen. Only the heading answers previous and next, with a short nudge.
#[component]
fn PeriodHeading(view: CalendarView, date: Moment, direction: i64) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let title = period_title_for(date, view);
    let caption = period_caption_of(date, view);
    let motion = title_variants_of(direction, should_reduce_motion());
    let swap = use_swap(&title, |title: &PeriodTitle| title.key.clone());
    let rows = swap.rows();
    rsx! {
        div { class: "flex min-w-0 flex-1 items-baseline gap-2",
            h2 { class: "relative flex min-w-0 text-sm font-semibold @2xl:text-base",
                span { class: "sr-only", aria_live: "polite", "{title.full}" }
                for row in rows {
                    TitleRow {
                        key: "{row.key}",
                        presence: row.presence,
                        motion,
                        title: row.item.clone(),
                    }
                }
            }
            if let Some(caption) = caption {
                span { class: "text-muted-foreground hidden shrink-0 text-xs @3xl:inline",
                    "{caption}"
                }
            }
        }
    }
}

/// Today, previous and next, and the period heading, then the switcher and
/// the actions. On a narrow calendar the switcher takes a row of its own.
#[component]
pub fn CalendarHeader(
    view: CalendarView,
    date: Moment,
    /// `1` after next, `-1` after previous, `0` when the view changes.
    direction: i64,
    on_previous: EventHandler<MouseEvent>,
    on_next: EventHandler<MouseEvent>,
    on_today: EventHandler<MouseEvent>,
    /// Placed before Today, for example a button that opens a sidebar.
    start: Option<Element>,
    children: Element,
) -> Element {
    let unit = period_unit_of(view);
    let previous_label = format!("Previous {unit}");
    let next_label = format!("Next {unit}");
    rsx! {
        div { class: "flex flex-wrap items-center gap-2 p-3 @2xl:flex-nowrap @2xl:gap-3 @2xl:px-4",
            {start}
            Button { variant: ButtonVariant::Outline, onclick: on_today, "Today" }
            div { class: "flex items-center",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    aria_label: previous_label,
                    onclick: on_previous,
                    ChevronLeftIcon {}
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    aria_label: next_label,
                    onclick: on_next,
                    ChevronRightIcon {}
                }
            }
            PeriodHeading { view, date, direction }
            {children}
        }
    }
}

//! The header of the calendar: today, previous and next, and the period on screen.

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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
fn TitleRow(
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    title: PeriodTitle,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span aria-hidden="true" class="min-w-0 truncate" style=move || presence.style() node_ref=presence.node()>
            <span class="@xl:hidden">{title.short}</span>
            <span class="hidden @xl:inline">{title.full}</span>
        </span>
    }
}

/// The period on screen. Only the heading answers previous and next, with a short nudge.
#[component]
fn PeriodHeading(
    #[prop(into)] view: Signal<CalendarView>,
    #[prop(into)] date: Signal<Moment>,
    #[prop(into)] direction: Signal<i64>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let title = Memo::new(move |_| period_title_for(date.get(), view.get()));
    let caption = move || period_caption_of(date.get(), view.get());
    let motion =
        Signal::derive(move || title_variants_of(direction.get(), should_reduce_motion.get()));
    let swap = use_swap(title, |title: &PeriodTitle| title.key.clone());
    let caption_view = move || {
        caption().map(|caption| {
            view! { <span class="text-muted-foreground hidden shrink-0 text-xs @3xl:inline">{caption}</span> }
        })
    };
    view! {
        <div class="flex min-w-0 flex-1 items-baseline gap-2">
            <h2 class="relative flex min-w-0 text-sm font-semibold @2xl:text-base">
                <span class="sr-only" aria-live="polite">{move || title.get().full}</span>
                <For each=move || swap.rows() key=|row| row.key.clone() let:row>
                    <TitleRow presence=row.presence motion=motion title=row.item />
                </For>
            </h2>
            {caption_view}
        </div>
    }
    .into_any()
}

/// Today, previous and next, and the period heading, then the switcher and
/// the actions. On a narrow calendar the switcher takes a row of its own.
#[component]
pub fn CalendarHeader(
    #[prop(into)] view: Signal<CalendarView>,
    #[prop(into)] date: Signal<Moment>,
    /// `1` after next, `-1` after previous, `0` when the view changes.
    #[prop(into)]
    direction: Signal<i64>,
    #[prop(into)] on_previous: Callback<ev::MouseEvent>,
    #[prop(into)] on_next: Callback<ev::MouseEvent>,
    #[prop(into)] on_today: Callback<ev::MouseEvent>,
    /// Placed before Today, for example a button that opens a sidebar.
    #[prop(optional, into)]
    start: Option<ViewFn>,
    children: Children,
) -> impl IntoView {
    let previous_label = move || format!("Previous {}", period_unit_of(view.get()));
    let next_label = move || format!("Next {}", period_unit_of(view.get()));
    view! {
        <div class="flex flex-wrap items-center gap-2 p-3 @2xl:flex-nowrap @2xl:gap-3 @2xl:px-4">
            {start.map(|start| start.run())}
            <Button variant=ButtonVariant::Outline on_click=on_today>
                "Today"
            </Button>
            <div class="flex items-center">
                <Button variant=ButtonVariant::Ghost size=ButtonSize::Icon attr:aria-label=previous_label on_click=on_previous>
                    <ChevronLeftIcon />
                </Button>
                <Button variant=ButtonVariant::Ghost size=ButtonSize::Icon attr:aria-label=next_label on_click=on_next>
                    <ChevronRightIcon />
                </Button>
            </div>
            <PeriodHeading view=view date=date direction=direction />
            {children()}
        </div>
    }
    .into_any()
}

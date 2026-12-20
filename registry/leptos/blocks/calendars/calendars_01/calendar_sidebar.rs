//! New event, a month that moves the main calendar, and the calendars that filter it.

use leptos::prelude::*;
use ndekoui_leptos::date::CalendarDate;
use ndekoui_leptos::icons::PlusIcon;
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::event_calendar::parts::calendar_time::Moment;
use crate::components::event_calendar::parts::index::MiniMonth;
use crate::components::event_calendar::parts::types::{
    CalendarEvent, EventColor, EventColorOption,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;

const ROW: &str = "flex h-8 w-full min-w-0 cursor-pointer items-center gap-2.5 rounded-md px-2 text-[13px] font-medium transition-colors duration-150 hover:bg-foreground/5";

const EASE_OUT: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);
const FADE_IN: Transition = Transition::tween(0.15, EASE_OUT);
const FADE_OUT: Transition = Transition::tween(0.1, EASE_OUT);

fn exit_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    FADE_OUT
}

/// "Show all" fades in and out; with reduced motion it leaves at once.
fn show_all_fade_of(should_reduce_motion: bool) -> PresenceMotion {
    PresenceMotion {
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
        transition: FADE_IN,
        delay: 0.0,
        exit_transition: exit_transition_of(should_reduce_motion),
        exit_delay: 0.0,
    }
}

/// The checkbox takes the colour of its calendar instead of the brand fill.
fn calendar_tint_of(color: EventColor) -> String {
    format!("--primary:var(--{})", color.token())
}

fn is_calendar_shown(hidden_colors: &[EventColor], color: EventColor) -> bool {
    !hidden_colors.contains(&color)
}

/// One calendar: a checkbox in its colour and its name.
#[component]
fn CalendarRow(
    calendar: &'static EventColorOption,
    #[prop(into)] is_shown: Signal<bool>,
    on_toggle: Callback<EventColor>,
) -> impl IntoView {
    let color = calendar.value;
    view! {
        <li>
            <label class=ROW>
                <Checkbox
                    checked=is_shown
                    on_checked_change=move |_: bool| on_toggle.run(color)
                    attr:style=calendar_tint_of(color)
                />
                <span class="min-w-0 flex-1 truncate">{calendar.label}</span>
            </label>
        </li>
    }
}

/// The calendars that filter the events, and "Show all" while one is hidden.
#[component]
fn CalendarList(
    calendars: &'static [EventColorOption],
    #[prop(into)] hidden_colors: Signal<Vec<EventColor>>,
    on_toggle: Callback<EventColor>,
    on_show_all: Callback<()>,
) -> impl IntoView {
    let heading_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let has_hidden = Signal::derive(move || hidden_colors.with(|hidden| !hidden.is_empty()));
    let fade = Signal::derive(move || show_all_fade_of(should_reduce_motion.get()));
    let show_all = use_presence(has_hidden, fade);
    // Built lazily, inside the list, so each row sees its parents.
    let rows = move || {
        calendars
            .iter()
            .map(|calendar| {
                let color = calendar.value;
                let is_shown = Signal::derive(move || {
                    hidden_colors.with(|hidden| is_calendar_shown(hidden, color))
                });
                view! { <CalendarRow calendar=calendar is_shown=is_shown on_toggle=on_toggle /> }
            })
            .collect_view()
    };
    view! {
        <section aria-labelledby=heading_id.clone() class="flex flex-col gap-1">
            <div class="flex h-7 items-center justify-between gap-2 ps-2">
                <h2 id=heading_id.clone() class="text-muted-foreground text-xs font-medium">
                    "My calendars"
                </h2>
                <Show when=move || show_all.is_mounted()>
                    <div style=move || show_all.style() node_ref=show_all.node()>
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            on_click=move |_| on_show_all.run(())
                        >
                            "Show all"
                        </Button>
                    </div>
                </Show>
            </div>
            <ul class="flex flex-col gap-px">{rows}</ul>
        </section>
    }
}

/// New event, a month that moves the main calendar, and the calendars that filter it.
#[component]
pub fn CalendarSidebar(
    #[prop(into)] events: Signal<Vec<CalendarEvent>>,
    #[prop(into)] date: Signal<Moment>,
    #[prop(into)] shown_month: Signal<CalendarDate>,
    #[prop(into)] on_shown_month_change: Callback<CalendarDate>,
    #[prop(into)] on_pick_day: Callback<Moment>,
    calendars: &'static [EventColorOption],
    #[prop(into)] hidden_colors: Signal<Vec<EventColor>>,
    #[prop(into)] on_toggle_calendar: Callback<EventColor>,
    #[prop(into)] on_show_all_calendars: Callback<()>,
    #[prop(into)] on_create: Callback<()>,
) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-5">
            <Button size=ButtonSize::Lg class="w-full" on_click=move |_| on_create.run(())>
                <PlusIcon />
                "New event"
            </Button>
            <MiniMonth
                events=events
                selected=date
                on_select=on_pick_day
                month=shown_month
                on_month_change=on_shown_month_change
                class="mx-auto"
            />
            <CalendarList
                calendars=calendars
                hidden_colors=hidden_colors
                on_toggle=on_toggle_calendar
                on_show_all=on_show_all_calendars
            />
        </div>
    }
}

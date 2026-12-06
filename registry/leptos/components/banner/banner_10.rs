use leptos::prelude::*;
use leptos::web_sys::js_sys::Date;
use ndekoui_leptos::effect::start_interval;
use ndekoui_leptos::icons::{TicketPercentIcon, XIcon};
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMotion, Target, Transition, use_presence,
};
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const SECOND_MS: u64 = 1000;

const SECONDS_PER_MINUTE: i64 = 60;

const SECONDS_PER_HOUR: i64 = 3600;

const CLOCK_NOT_STARTED: i64 = 0;

const EMPTY_DIGITS: &str = "--";

const COLLAPSE_TRANSITION: Transition =
    Transition::tween(0.2, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const DISMISS_TRANSITION: Transition =
    Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const COLLAPSE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: COLLAPSE_TRANSITION,
    delay: 0.0,
    exit_transition: DISMISS_TRANSITION,
    exit_delay: 0.0,
};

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
    transition: COLLAPSE_TRANSITION,
    delay: 0.0,
    exit_transition: DISMISS_TRANSITION,
    exit_delay: 0.0,
};

const TIMER: &str = "bg-card hairline-ring ring-border hairline-divide-x divide-border flex h-7 items-center rounded-md text-[13px] tabular-nums";

/// The hours, minutes and seconds left, as two digits each.
#[derive(Clone, PartialEq)]
struct Countdown {
    hours: String,
    minutes: String,
    seconds: String,
}

fn collapse_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    COLLAPSE_VARIANTS
}

fn current_second() -> i64 {
    let seconds = now_ms() / SECOND_MS as f64;
    seconds.floor() as i64
}

/// Seconds from `epoch_second` to the next midnight of the page's time
/// zone. Runs on the page only.
fn seconds_until_midnight(epoch_second: i64) -> i64 {
    let midnight = Date::new_0();
    let epoch_ms = epoch_second * SECOND_MS as i64;
    midnight.set_time(epoch_ms as f64);
    midnight.set_hours(24);
    midnight.set_minutes(0);
    midnight.set_seconds(0);
    midnight.set_milliseconds(0);
    let midnight_ms = midnight.get_time();
    let midnight_seconds = midnight_ms / SECOND_MS as f64;
    let midnight_second = midnight_seconds.floor() as i64;
    midnight_second - epoch_second
}

fn two_digits(value: i64) -> String {
    format!("{value:02}")
}

fn countdown_of(epoch_second: i64) -> Countdown {
    if epoch_second == CLOCK_NOT_STARTED {
        return Countdown {
            hours: EMPTY_DIGITS.to_string(),
            minutes: EMPTY_DIGITS.to_string(),
            seconds: EMPTY_DIGITS.to_string(),
        };
    }
    let remaining = seconds_until_midnight(epoch_second);
    let hours = remaining / SECONDS_PER_HOUR;
    let seconds_in_hour = remaining % SECONDS_PER_HOUR;
    let minutes = seconds_in_hour / SECONDS_PER_MINUTE;
    let seconds = remaining % SECONDS_PER_MINUTE;
    Countdown {
        hours: two_digits(hours),
        minutes: two_digits(minutes),
        seconds: two_digits(seconds),
    }
}

/// A sale banner with a live countdown to midnight. The server draws empty
/// digits; the page's clock fills them once mounted.
#[component]
pub fn Banner10() -> impl IntoView {
    let is_visible = RwSignal::new(true);
    let should_reduce_motion = use_prefers_reduced_motion();
    let collapse_variants = move || collapse_variants_of(should_reduce_motion.get());
    let presence = use_presence(
        Signal::derive(move || is_visible.get()),
        Signal::derive(collapse_variants),
    );
    let epoch_second = RwSignal::new(CLOCK_NOT_STARTED);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let tick = move || epoch_second.set(current_second());
        tick();
        let interval = start_interval(tick, SECOND_MS);
        on_cleanup(move || interval.clear());
    });
    let countdown = Memo::new(move |_| countdown_of(epoch_second.get()));
    let dismiss = move |_| is_visible.set(false);
    view! {
        <Show when=move || presence.is_mounted()>
            <div
                class="bg-primary/[0.06] hairline-ring ring-primary/15 dark:bg-primary/10 @container w-full overflow-hidden rounded-xl"
                style=move || presence.style()
                node_ref=presence.node()
            >
                <div class="flex gap-2 px-4 py-3 @xl:items-center">
                    <div class="flex grow gap-3 @xl:items-center">
                        <StatusOrb
                            tone=StatusOrbTone::Brand
                            glyph=|| view! { <TicketPercentIcon stroke_width=2.25 /> }
                            class="m-1"
                        />
                        <div class="flex grow flex-col justify-between gap-3 @xl:flex-row @xl:items-center">
                            <div class="flex flex-col gap-0.5 text-[13px]">
                                <p class="font-medium">"Spring sale ends at midnight"</p>
                                <p class="text-muted-foreground">
                                    "Annual plans are 30% off until the end of the day."
                                </p>
                            </div>
                            <div class="flex flex-wrap items-center gap-3">
                                <div role="timer" class=TIMER>
                                    <span class="px-2">
                                        {move || countdown.get().hours}
                                        <span class="text-muted-foreground">"h"</span>
                                    </span>
                                    <span class="px-2">
                                        {move || countdown.get().minutes}
                                        <span class="text-muted-foreground">"m"</span>
                                    </span>
                                    <span class="px-2">
                                        {move || countdown.get().seconds}
                                        <span class="text-muted-foreground">"s"</span>
                                    </span>
                                </div>
                                <Button size=ButtonSize::Sm>"Buy now"</Button>
                            </div>
                        </div>
                    </div>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        class="-me-2 @xl:-my-0.5"
                        attr:aria-label="Dismiss banner"
                        on_click=dismiss
                    >
                        <XIcon class="opacity-60" />
                    </Button>
                </div>
            </div>
        </Show>
    }
}

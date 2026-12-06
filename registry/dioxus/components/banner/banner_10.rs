use dioxus::prelude::*;
use ndekoui_dioxus::icons::{TicketPercentIcon, XIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceMotion, Target, Transition, use_presence,
};
use ndekoui_dioxus::time::Ticker;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const SECOND_MS: u64 = 1000;

const SECONDS_PER_MINUTE: i64 = 60;

const SECONDS_PER_HOUR: i64 = 3600;

const EMPTY_DIGITS: &str = "--";

/// Sends the seconds from now to the next midnight of the page's time zone.
const READ_SECONDS_UNTIL_MIDNIGHT: &str = r#"
const epochSecond = Math.floor(Date.now() / 1000);
const midnight = new Date(epochSecond * 1000);
midnight.setHours(24, 0, 0, 0);
const midnightSecond = Math.floor(midnight.getTime() / 1000);
dioxus.send(midnightSecond - epochSecond);
"#;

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

/// The seconds left until the page's midnight, as the page reads them.
async fn page_seconds_until_midnight() -> Option<i64> {
    let mut script = document::eval(READ_SECONDS_UNTIL_MIDNIGHT);
    let received = script.recv::<i64>().await;
    received.ok()
}

fn two_digits(value: i64) -> String {
    format!("{value:02}")
}

fn countdown_of(remaining: Option<i64>) -> Countdown {
    let Some(remaining) = remaining else {
        return Countdown {
            hours: EMPTY_DIGITS.to_string(),
            minutes: EMPTY_DIGITS.to_string(),
            seconds: EMPTY_DIGITS.to_string(),
        };
    };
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
pub fn Banner10() -> Element {
    let mut is_visible = use_signal(|| true);
    let should_reduce_motion = use_prefers_reduced_motion();
    let collapse_variants = collapse_variants_of(should_reduce_motion());
    let presence = use_presence(is_visible(), collapse_variants);
    let mut remaining = use_signal(|| None::<i64>);
    // Effects run after mount, and never on the server. The task, and its
    // ticker with it, ends with the component.
    use_effect(move || {
        spawn(async move {
            let mut ticker = Ticker::every_ms(SECOND_MS);
            loop {
                let read = page_seconds_until_midnight().await;
                remaining.set(read);
                let is_ticking = ticker.next().await;
                if !is_ticking {
                    return;
                }
            }
        });
    });
    let countdown = countdown_of(remaining());
    let dismiss = move |_| is_visible.set(false);
    rsx! {
        if presence.is_mounted() {
            div {
                class: "bg-primary/[0.06] hairline-ring ring-primary/15 dark:bg-primary/10 @container w-full overflow-hidden rounded-xl",
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                div { class: "flex gap-2 px-4 py-3 @xl:items-center",
                    div { class: "flex grow gap-3 @xl:items-center",
                        StatusOrb {
                            tone: StatusOrbTone::Brand,
                            glyph: rsx! {
                                TicketPercentIcon { stroke_width: 2.25 }
                            },
                            class: "m-1",
                        }
                        div { class: "flex grow flex-col justify-between gap-3 @xl:flex-row @xl:items-center",
                            div { class: "flex flex-col gap-0.5 text-[13px]",
                                p { class: "font-medium", "Spring sale ends at midnight" }
                                p { class: "text-muted-foreground",
                                    "Annual plans are 30% off until the end of the day."
                                }
                            }
                            div { class: "flex flex-wrap items-center gap-3",
                                div { role: "timer", class: TIMER,
                                    span { class: "px-2",
                                        "{countdown.hours}"
                                        span { class: "text-muted-foreground", "h" }
                                    }
                                    span { class: "px-2",
                                        "{countdown.minutes}"
                                        span { class: "text-muted-foreground", "m" }
                                    }
                                    span { class: "px-2",
                                        "{countdown.seconds}"
                                        span { class: "text-muted-foreground", "s" }
                                    }
                                }
                                Button { size: ButtonSize::Sm, "Buy now" }
                            }
                        }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        class: "-me-2 @xl:-my-0.5",
                        aria_label: "Dismiss banner",
                        onclick: dismiss,
                        XIcon { class: "opacity-60" }
                    }
                }
            }
        }
    }
}

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{CubicBezier, Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

/// One billing period, with the saving it brings if any.
struct BillingPeriod {
    value: &'static str,
    label: &'static str,
    saving: Option<&'static str>,
}

const BILLING_PERIODS: [BillingPeriod; 2] = [
    BillingPeriod {
        value: "monthly",
        label: "Monthly",
        saving: None,
    },
    BillingPeriod {
        value: "yearly",
        label: "Yearly",
        saving: Some("-20%"),
    },
];

const INDICATOR_TRANSITION: Transition =
    Transition::tween(0.2, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const INDICATOR: &str = concat!(
    "absolute inset-0 -z-10 rounded-md bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 ",
    "dark:bg-foreground/[0.09] dark:ring-foreground/15",
);

const PERIOD_OPTION: &str = concat!(
    "relative inline-flex h-7 cursor-pointer select-none items-center justify-center gap-1.5 whitespace-nowrap rounded-md px-3 text-[13px] font-medium text-muted-foreground transition-colors duration-150 ",
    "hover:text-foreground has-data-checked:text-foreground has-focus-visible:ring-[3px] has-focus-visible:ring-ring/25",
);

fn indicator_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    INDICATOR_TRANSITION
}

fn saving_tone_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "text-success-foreground transition-colors duration-150";
    }
    "text-muted-foreground transition-colors duration-150"
}

/// The raised card that travels to the picked period, as a `layoutId`
/// does.
#[component]
fn Indicator(travel: TravelGroup, transition: Transition) -> Element {
    let mark = use_travel(travel, transition);
    rsx! {
        span {
            class: INDICATOR,
            "data-ndekoui-travel": mark.mark(),
            onmounted: move |event| mark.on_mounted(event),
        }
    }
}

/// Monthly or yearly billing: a raised card slides to the pick and the
/// yearly saving lights up with it.
#[component]
pub fn Radio20() -> Element {
    let indicator = use_travel_group();
    let mut period = use_signal(|| "yearly".to_string());
    let should_reduce_motion = use_prefers_reduced_motion();
    let indicator_transition = indicator_transition_of(should_reduce_motion());
    let picked = period();
    let change_period = move |next: String| period.set(next);
    rsx! {
        RadioGroup {
            value: picked.clone(),
            on_value_change: change_period,
            aria_label: "Billing period",
            class: "bg-foreground/[0.05] isolate inline-flex gap-0.5 rounded-lg p-0.5",
            for option in BILLING_PERIODS.iter() {
                label { key: "{option.value}", class: PERIOD_OPTION,
                    RadioGroupItem { value: option.value, class: "sr-only" }
                    if picked == option.value {
                        Indicator {
                            travel: indicator,
                            transition: indicator_transition,
                        }
                    }
                    "{option.label}"
                    if let Some(saving) = option.saving {
                        span { class: saving_tone_of(picked == option.value), "{saving}" }
                    }
                }
            }
        }
    }
}

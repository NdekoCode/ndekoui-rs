use dioxus::prelude::*;
use ndekoui_dioxus::motion::{Transition, TravelGroup, use_travel};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::motion_presets::INSTANT;
use crate::components::ui::wash::Wash;

use super::data::{BillingPeriod, PLANS, Plan};
use super::pricing_model::{MONEY_FORMAT, format_rate, seat_price_of};

const GLIDE: Transition = Transition::spring(0.45, 0.0);

const COLUMN: &str = "bg-foreground/[0.03] dark:bg-foreground/[0.04] relative isolate flex flex-col gap-3 rounded-xl p-4";

fn glide_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    GLIDE
}

fn current_of(is_fit: bool) -> Option<&'static str> {
    if is_fit {
        return Some("true");
    }
    None
}

/// The lifted marker behind the plan that fits, gliding to the next plan
/// that fits as a `layoutId` does.
#[component]
fn FitMarker(marker: TravelGroup, glide: Transition) -> Element {
    let travel = use_travel(marker, glide);
    rsx! {
        span {
            aria_hidden: "true",
            class: "surface-brand absolute inset-0 -z-10 rounded-xl",
            "data-ndekoui-travel": travel.mark(),
            onmounted: move |event| travel.on_mounted(event),
            Wash {}
            span { class: "text-primary-ink absolute end-4 top-4 text-xs font-medium",
                "Fits"
            }
        }
    }
}

#[component]
fn PlanColumn(
    plan: &'static Plan,
    period: BillingPeriod,
    fit: &'static Plan,
    marker: TravelGroup,
    glide: Transition,
) -> Element {
    let is_fit = fit.id == plan.id;
    let seat_price = seat_price_of(plan, period);
    let extra_hour_price = format_rate(plan.price_per_extra_hour);
    let hours_text = format!("{} hours included per seat", plan.included_hours_per_seat);
    let extra_text = format!("{extra_hour_price} per extra hour");
    let seats_text = format!("Up to {} seats", plan.max_seats);
    rsx! {
        li { "aria-current": current_of(is_fit), class: COLUMN,
            if is_fit {
                FitMarker { marker, glide }
            }
            h3 { class: "text-sm font-medium",
                "{plan.name}"
                if is_fit {
                    span { class: "sr-only", ", fits your numbers" }
                }
            }
            p { class: "flex items-baseline gap-1.5",
                MotionNumber {
                    value: seat_price,
                    format: MONEY_FORMAT,
                    class: "text-2xl font-semibold",
                }
                span { class: "text-muted-foreground text-xs", "per seat a month" }
            }
            ul { class: "text-muted-foreground flex flex-col gap-1 text-xs tabular-nums",
                li { "{hours_text}" }
                li { "{extra_text}" }
                li { "{seats_text}" }
            }
        }
    }
}

/// The plans side by side, with one lifted marker that glides to the plan
/// that fits.
#[component]
pub fn PlanColumns(
    period: BillingPeriod,
    fit: &'static Plan,
    /// Unique to this block on the page, so two calculators never share a
    /// marker.
    marker: TravelGroup,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let glide = glide_of(should_reduce_motion());
    rsx! {
        ul { aria_label: "Plans", class: "grid gap-2 @xl:grid-cols-3",
            for plan in PLANS {
                PlanColumn {
                    key: "{plan.id}",
                    plan,
                    period,
                    fit,
                    marker,
                    glide,
                }
            }
        }
    }
}

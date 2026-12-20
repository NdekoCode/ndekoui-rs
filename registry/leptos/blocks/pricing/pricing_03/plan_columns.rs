use leptos::prelude::*;
use ndekoui_leptos::motion::{Transition, TravelGroup, use_travel};
use ndekoui_leptos::use_prefers_reduced_motion;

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
fn FitMarker(marker: TravelGroup, glide: Signal<Transition>) -> impl IntoView {
    let travel = use_travel(marker, glide);
    view! {
        <span
            node_ref=travel.node()
            aria-hidden="true"
            class="surface-brand absolute inset-0 -z-10 rounded-xl"
        >
            <Wash />
            <span class="text-primary-ink absolute end-4 top-4 text-xs font-medium">"Fits"</span>
        </span>
    }
}

#[component]
fn PlanColumn(
    plan: &'static Plan,
    period: Signal<BillingPeriod>,
    fit: Signal<&'static Plan>,
    marker: TravelGroup,
    glide: Signal<Transition>,
) -> impl IntoView {
    let is_fit = Memo::new(move |_| fit.get().id == plan.id);
    let seat_price = Signal::derive(move || seat_price_of(plan, period.get()));
    let extra_hour_price = format_rate(plan.price_per_extra_hour);
    let hours_text = format!("{} hours included per seat", plan.included_hours_per_seat);
    let extra_text = format!("{extra_hour_price} per extra hour");
    let seats_text = format!("Up to {} seats", plan.max_seats);
    let aria_current = move || current_of(is_fit.get());
    let fit_marker = move || {
        let is_shown = is_fit.get();
        is_shown.then(|| view! { <FitMarker marker=marker glide=glide /> })
    };
    let fit_note = move || {
        let is_shown = is_fit.get();
        is_shown.then(|| view! { <span class="sr-only">", fits your numbers"</span> })
    };
    view! {
        <li aria-current=aria_current class=COLUMN>
            {fit_marker}
            <h3 class="text-sm font-medium">{plan.name}{fit_note}</h3>
            <p class="flex items-baseline gap-1.5">
                <MotionNumber value=seat_price format=MONEY_FORMAT class="text-2xl font-semibold" />
                <span class="text-muted-foreground text-xs">"per seat a month"</span>
            </p>
            <ul class="text-muted-foreground flex flex-col gap-1 text-xs tabular-nums">
                <li>{hours_text}</li>
                <li>{extra_text}</li>
                <li>{seats_text}</li>
            </ul>
        </li>
    }
}

/// The plans side by side, with one lifted marker that glides to the plan
/// that fits.
#[component]
pub fn PlanColumns(
    #[prop(into)] period: Signal<BillingPeriod>,
    #[prop(into)] fit: Signal<&'static Plan>,
    /// Unique to this block on the page, so two calculators never share a
    /// marker.
    marker: TravelGroup,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let glide = Signal::derive(move || glide_of(should_reduce_motion.get()));
    let columns = PLANS
        .iter()
        .map(|plan| {
            view! { <PlanColumn plan=plan period=period fit=fit marker=marker glide=glide /> }
        })
        .collect_view();
    view! { <ul aria-label="Plans" class="grid gap-2 @xl:grid-cols-3">{columns}</ul> }
}

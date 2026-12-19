pub mod data;
pub mod incidents;
pub mod latency_chart;
pub mod services;
pub mod session;
pub mod subscribe;

use dioxus::prelude::*;

use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use self::data::{
    MODELS_DURING_FAULT, PRODUCT_NAME, Reading, SERVICES, Service, ServiceId, service_of,
};
use self::incidents::Incidents;
use self::latency_chart::LatencyChart;
use self::services::ServiceList;
use self::session::{
    CONFIRM_MS, StatusAction, StatusState, has_incident_today, is_fault_open, is_slow_now, session,
};
use self::subscribe::Subscribe;

fn headline_of(is_degraded: bool) -> &'static str {
    if is_degraded {
        return "Model endpoints are slower than usual";
    }
    "All systems operational"
}

fn orb_tone_of(is_degraded: bool) -> StatusOrbTone {
    if is_degraded {
        return StatusOrbTone::Warning;
    }
    StatusOrbTone::Success
}

/// While the fault slows the model endpoints, their chart shows the end of
/// both lines lifted.
fn chart_service_of(state: &StatusState) -> &'static Service {
    let is_models = state.selected == ServiceId::Models;
    let is_slow = is_models && is_slow_now(state);
    if is_slow {
        return &MODELS_DURING_FAULT;
    }
    service_of(state.selected)
}

/// The day the demonstration reads leaves with the demonstration.
fn demo_reading_of(is_demonstrating: bool, reading: Option<Reading>) -> Option<Reading> {
    if is_demonstrating {
        return reading;
    }
    None
}

/// A status page while an incident unfolds: the model endpoints slow down,
/// the incident gets its updates until it is resolved, and a visitor
/// subscribes to the next ones.
#[component]
pub fn AgentOps03() -> Element {
    let session = use_session(session());
    let timeouts = use_timeouts();
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let pressed = session.pressed();
    let is_degraded = is_fault_open(&state);
    let headline = headline_of(is_degraded);
    let chart_service = chart_service_of(&state);
    let demo_reading = demo_reading_of(is_autoplaying, state.reading);
    let message = spoken_unless(is_autoplaying, headline).to_string();
    let can_replay = session.is_finished() && !is_autoplaying;
    let has_fault_today = has_incident_today(&state);
    let is_subscribe_pressed = pressed == Some("subscribe");
    let service_count = SERVICES.len();
    let subscribe = move |_: ()| {
        session.act(StatusAction::Subscribe);
        let confirm = move || session.act(StatusAction::Subscribed);
        timeouts.schedule(confirm, u64::from(CONFIRM_MS));
    };

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container min-h-dvh w-full",
                div { class: "mx-auto flex max-w-5xl flex-col gap-5 p-4 @3xl:gap-6 @3xl:p-8",
                    header { class: "flex flex-wrap items-center gap-x-4 gap-y-3",
                        StatusOrb { tone: orb_tone_of(is_degraded) }
                        div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                            h1 { class: "text-xl font-semibold text-balance",
                                Swap { swap_key: headline, "{headline}" }
                            }
                            p { class: "text-muted-foreground text-xs",
                                "{PRODUCT_NAME} status · {service_count} services · Illustrative figures"
                            }
                        }
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: move |_| session.restart(),
                            label: "Replay the incident",
                        }
                    }

                    div { class: "flex flex-col gap-4 @4xl:grid @4xl:grid-cols-2 @4xl:items-start @4xl:gap-5",
                        div { class: "min-w-0 @4xl:order-2",
                            LatencyChart { service: chart_service }
                        }
                        div { class: "min-w-0 @4xl:order-1",
                            ServiceList {
                                selected: state.selected,
                                has_fault_today,
                                is_fault_open: is_degraded,
                                demo_reading,
                                pressed,
                                on_select: move |id: ServiceId| session.act(StatusAction::Selected(id)),
                            }
                        }
                    }

                    div { class: "flex flex-col gap-5 @4xl:grid @4xl:grid-cols-[minmax(0,1fr)_22rem] @4xl:items-start @4xl:gap-8",
                        Incidents { live_updates_out: state.updates_out }
                        Subscribe {
                            email: state.email.clone(),
                            subscription: state.subscription,
                            is_pressed: is_subscribe_pressed,
                            on_email_change: move |text: String| session.act(StatusAction::Typed(text)),
                            on_subscribe: subscribe,
                            on_unsubscribe: move |_| session.act(StatusAction::Unsubscribed),
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}

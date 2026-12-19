pub mod data;
pub mod incidents;
pub mod latency_chart;
pub mod services;
pub mod session;
pub mod subscribe;

use leptos::html::Div;
use leptos::prelude::*;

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
pub fn AgentOps03() -> impl IntoView {
    let session = use_session::<Div, _, _>(session());
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let timeouts = use_timeouts();
    let is_degraded = Memo::new(move |_| state.with(is_fault_open));
    let headline = Signal::derive(move || headline_of(is_degraded.get()).to_string());
    let orb_tone = Signal::derive(move || orb_tone_of(is_degraded.get()));
    let chart_service = Signal::derive(move || state.with(chart_service_of));
    let selected = Signal::derive(move || state.with(|current| current.selected));
    let has_fault_today = Signal::derive(move || state.with(has_incident_today));
    let demo_reading = Signal::derive(move || {
        let reading = state.with(|current| current.reading);
        demo_reading_of(is_autoplaying.get(), reading)
    });
    let message = Signal::derive(move || {
        let current = headline.get();
        spoken_unless(is_autoplaying.get(), &current).to_string()
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let updates_out = Signal::derive(move || state.with(|current| current.updates_out));
    let email = Signal::derive(move || state.with(|current| current.email.clone()));
    let subscription = Signal::derive(move || state.with(|current| current.subscription));
    let is_subscribe_pressed = Signal::derive(move || pressed.get() == Some("subscribe"));
    let select = Callback::new(move |id: ServiceId| act.run(StatusAction::Selected(id)));
    let type_email = Callback::new(move |text: String| act.run(StatusAction::Typed(text)));
    let subscribe = Callback::new(move |_: ()| {
        act.run(StatusAction::Subscribe);
        let confirm = move || act.run(StatusAction::Subscribed);
        timeouts.schedule(confirm, u64::from(CONFIRM_MS));
    });
    let unsubscribe = Callback::new(move |_: ()| act.run(StatusAction::Unsubscribed));
    let service_count = SERVICES.len();
    let summary =
        format!("{PRODUCT_NAME} status · {service_count} services · Illustrative figures");

    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=session.node_ref
                class="bg-background text-foreground @container min-h-dvh w-full"
            >
                <div class="mx-auto flex max-w-5xl flex-col gap-5 p-4 @3xl:gap-6 @3xl:p-8">
                    <header class="flex flex-wrap items-center gap-x-4 gap-y-3">
                        <StatusOrb tone=orb_tone />
                        <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                            <h1 class="text-xl font-semibold text-balance">
                                <Swap swap_key=headline>{move || headline.get()}</Swap>
                            </h1>
                            <p class="text-muted-foreground text-xs">{summary}</p>
                        </div>
                        <ReplayButton
                            is_shown=can_replay
                            on_replay=session.restart
                            label="Replay the incident"
                        />
                    </header>

                    <div class="flex flex-col gap-4 @4xl:grid @4xl:grid-cols-2 @4xl:items-start @4xl:gap-5">
                        <div class="min-w-0 @4xl:order-2">
                            <LatencyChart service=chart_service />
                        </div>
                        <div class="min-w-0 @4xl:order-1">
                            <ServiceList
                                selected=selected
                                has_fault_today=has_fault_today
                                is_fault_open=is_degraded
                                demo_reading=demo_reading
                                pressed=pressed
                                on_select=select
                            />
                        </div>
                    </div>

                    <div class="flex flex-col gap-5 @4xl:grid @4xl:grid-cols-[minmax(0,1fr)_22rem] @4xl:items-start @4xl:gap-8">
                        <Incidents live_updates_out=updates_out />
                        <Subscribe
                            email=email
                            subscription=subscription
                            is_pressed=is_subscribe_pressed
                            on_email_change=type_email
                            on_subscribe=subscribe
                            on_unsubscribe=unsubscribe
                        />
                    </div>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}

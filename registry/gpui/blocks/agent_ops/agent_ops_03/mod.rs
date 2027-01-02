pub mod data;
pub mod incidents;
pub mod latency_chart;
pub mod services;
pub mod session;
pub mod subscribe;

use ndekoui_gpui::prelude::*;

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

fn chart_service_of(state: &StatusState) -> &'static Service {
    let is_models = state.selected == ServiceId::Models;
    let is_slow = is_models && is_slow_now(state);
    if is_slow {
        return &MODELS_DURING_FAULT;
    }
    service_of(state.selected)
}

fn demo_reading_of(is_demonstrating: bool, reading: Option<Reading>) -> Option<Reading> {
    if is_demonstrating {
        return reading;
    }
    None
}

pub struct AgentOps03 {
    key: Key,
}

component!(AgentOps03);
ndekoui_gpui::default_new!(AgentOps03);

#[allow(dead_code)]
impl AgentOps03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AgentOps03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session());
        let timeouts = use_timeouts(window, cx);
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
        let subscribe = {
            let session = session.clone();
            move |_: ()| {
                session.act(StatusAction::Subscribe);
                let confirm = {
                    let session = session.clone();
                    move || session.act(StatusAction::Subscribed)
                };
                timeouts.schedule(confirm, u64::from(CONFIRM_MS));
            }
        };

        ClockGate::new()
            .is_active(session.is_in_view())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().background)
                            .text_color(theme().foreground)
                            .container()
                            .min_h(vh(100.0))
                            .w_full(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .max_w(rems(64.0))
                                    .flex_col()
                                    .gap_5()
                                    .p_4()
                                    .at_container(px(768.0), |look| look.gap_6().p_8()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_x_4()
                                            .gap_y_3(),
                                    )
                                    .child(StatusOrb::new().tone(orb_tone_of(is_degraded)))
                                    .child(
                                        div()
                                            .look(
                                                Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5(),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_xl()
                                                            .line_height(rems(1.75))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .balance(),
                                                    )
                                                    .child(
                                                        Swap::new().swap_key(headline).content(move || headline),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(
                                                        format!(
                                                            "{PRODUCT_NAME} status · {service_count} services · Illustrative figures"
                                                        ),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        ReplayButton::new()
                                            .is_shown(can_replay)
                                            .on_replay({
                                                let session = session.clone();
                                                move |_| session.restart()
                                            })
                                            .label("Replay the incident"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .gap_4()
                                            .at_container(
                                                px(896.0),
                                                |look| look.grid().grid_cols(2).items_start().gap_5(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .min_w_0()
                                                    .at_container(px(896.0), |look| look.order(2)),
                                            )
                                            .child(LatencyChart::new(chart_service)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .min_w_0()
                                                    .at_container(px(896.0), |look| look.order(1)),
                                            )
                                            .child(
                                                ServiceList::new(state.selected)
                                                    .has_fault_today(has_fault_today)
                                                    .is_fault_open(is_degraded)
                                                    .demo_reading(demo_reading)
                                                    .pressed(pressed)
                                                    .on_select({
                                                        let session = session.clone();
                                                        move |id: ServiceId| session.act(StatusAction::Selected(id))
                                                    }),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .gap_5()
                                            .at_container(
                                                px(896.0),
                                                |look| {
                                                    look
                                                        .grid()
                                                        .grid_columns(&[Track::Fr(1.0), Track::Rem(22.0)])
                                                        .items_start()
                                                        .gap_8()
                                                },
                                            ),
                                    )
                                    .child(Incidents::new().live_updates_out(state.updates_out))
                                    .child(
                                        Subscribe::new(state.subscription)
                                            .email(state.email.clone())
                                            .is_pressed(is_subscribe_pressed)
                                            .on_email_change({
                                                let session = session.clone();
                                                move |text: String| session.act(StatusAction::Typed(text))
                                            })
                                            .on_subscribe(subscribe)
                                            .on_unsubscribe({
                                                let session = session.clone();
                                                move |_| session.act(StatusAction::Unsubscribed)
                                            }),
                                    ),
                            ),
                    )
                    .child(LiveRegion::new().message(message))
                    .child(session.probe()),
            )
    }
}

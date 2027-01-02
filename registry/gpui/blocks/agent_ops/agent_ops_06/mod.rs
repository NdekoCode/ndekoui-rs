pub mod data;
pub mod endpoint_detail;
pub mod endpoint_list;
pub mod inspector;
pub mod session;

use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::endpoint_detail::EndpointDetail;
use self::endpoint_list::{EndpointList, health_word_of, short_url_of};
use self::session::{RETRY_MS, WebhookAction, endpoint_of, health_of, session};

fn list_column_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .at_container(px(896.0), |look| look.block().w_96().flex_shrink_0())
        .starting(|look| look.opacity(0.0))
}

fn detail_column_look() -> Look {
    Look::new()
        .min_w_0()
        .flex_1()
        .at_container(px(896.0), |look| look.block())
}

fn list_visibility_of(is_detail_open: bool) -> Look {
    if is_detail_open {
        return Look::new().hidden();
    }
    Look::new().block()
}

fn detail_visibility_of(is_detail_open: bool) -> Look {
    if is_detail_open {
        return Look::new().block();
    }
    Look::new().hidden()
}

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

pub struct AgentOps06 {
    key: Key,
}

component!(AgentOps06);
ndekoui_gpui::default_new!(AgentOps06);

#[allow(dead_code)]
impl AgentOps06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AgentOps06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session());
        let timeouts = use_timeouts(window, cx);
        let state = session.state();
        let pressed = session.pressed();
        let is_autoplaying = session.is_autoplaying();
        let selected = endpoint_of(&state, &state.selected_id);
        let endpoint = selected.clone();
        let health = health_of(&state, &endpoint.id);
        let short_url = short_url_of(&endpoint.url);
        let health_word = health_word_of(health);
        let announcement = format!("{short_url}: {health_word}");
        let message = spoken_unless(is_autoplaying, &announcement).to_string();
        let is_finished = session.is_finished();
        let can_replay = is_finished && !is_autoplaying;
        let list_look = cn([list_column_look(), list_visibility_of(state.is_detail_open)]);
        let detail_look = cn([
            detail_column_look(),
            detail_visibility_of(state.is_detail_open),
        ]);
        let selected_id = state.selected_id.clone();
        let act = {
            let session = session.clone();
            move |action: WebhookAction| session.act(action)
        };
        let select = {
            let session = session.clone();
            move |id: String| {
                session.act(WebhookAction::Selected(id));
                focus_later("[data-back]");
            }
        };
        let back = {
            let session = session.clone();
            move |_: ()| {
                session.act(WebhookAction::Back);
                let selector = format!("[data-endpoint=\"{selected_id}\"]");
                focus_later(&selector);
            }
        };
        let retry = {
            let session = session.clone();
            move |id: &'static str| {
                session.act(WebhookAction::Retry(id));
                let retried = {
                    let session = session.clone();
                    move || session.act(WebhookAction::Retried(id))
                };
                timeouts.schedule(retried, u64::from(RETRY_MS));
            }
        };
        let open_form = {
            let session = session.clone();
            move |_: ()| {
                session.act(WebhookAction::FormOpened);
                focus_later("[data-form-first]");
            }
        };
        let close_form = {
            let session = session.clone();
            move |_: ()| {
                session.act(WebhookAction::FormClosed);
                focus_later("[data-add-endpoint]");
            }
        };

        ClockGate::new().is_active(session.is_in_view()).child(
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
                                .max_w(rems(72.0))
                                .flex_col()
                                .gap_4()
                                .p_4()
                                .at_container(px(768.0), |look| look.p_8())
                                .at_container(px(896.0), |look| {
                                    look.flex_row().items_start().gap_6()
                                }),
                        )
                        .child(
                            div()
                                .look(list_look)
                                .child(
                                    EndpointList::new(state.clone())
                                        .pressed(pressed)
                                        .on_action(act)
                                        .on_select(select)
                                        .on_open_form(open_form)
                                        .on_close_form(close_form),
                                )
                                .child(
                                    div().look(Look::new().flex().h_9().items_end()).child(
                                        ReplayButton::new()
                                            .is_shown(can_replay)
                                            .on_replay({
                                                let session = session.clone();
                                                move |_| session.restart()
                                            })
                                            .label("Replay the retry"),
                                    ),
                                ),
                        )
                        .child(
                            div().look(detail_look).child(
                                EndpointDetail::new(endpoint, state)
                                    .pressed(pressed)
                                    .on_action(act)
                                    .on_back(back)
                                    .on_retry(retry),
                            ),
                        ),
                )
                .child(LiveRegion::new().message(message))
                .child(session.probe()),
        )
    }
}

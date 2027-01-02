pub mod data;
pub mod email_form;
pub mod queue_card;
pub mod session;

use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::wash::Wash;

use self::data::SECTION;
use self::email_form::EmailForm;
use self::queue_card::QueueCard;
use self::session::{
    CtaAction, CtaState, FormStatus, LOOP_AFTER_MS, SEND_MS, SUBMIT, initial, reducer,
    resolved_count_of, resting, script,
};

fn spoken_line_of(state: &CtaState) -> String {
    match state.form {
        FormStatus::Invalid => "Enter an address like name@company.com".to_string(),
        FormStatus::Sending => "Sending your sign-in link".to_string(),
        FormStatus::Sent => format!("We sent a sign-in link to {}", state.sent_to),
        FormStatus::Idle => String::new(),
    }
}

pub struct Ctas03 {
    key: Key,
}

component!(Ctas03);
ndekoui_gpui::default_new!(Ctas03);

#[allow(dead_code)]
impl Ctas03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Ctas03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let kept = use_kept_height(window, cx);
        let title_id = use_id(window, cx);
        let is_sending = use_memo(window, cx, {
            let session = session.clone();
            move || {
                let state = session.state();
                state.form == FormStatus::Sending
            }
        });
        use_cleanup_effect(window, cx, {
            let session = session.clone();
            move || {
                let should_send = is_sending();
                if !should_send {
                    return;
                }
                let timeout = start_timeout(
                    {
                        let session = session.clone();
                        move || session.act(CtaAction::Sent)
                    },
                    SEND_MS,
                );
                on_cleanup(move || timeout.clear());
            }
        });
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let resolved = resolved_count_of(&state);
        let line = spoken_line_of(&state);
        let message = spoken_unless(is_autoplaying, &line).to_string();
        let has_finished = session.is_finished();
        let can_replay = has_finished && !is_autoplaying;
        let is_pressed = session.pressed() == Some(SUBMIT);
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new().container().min_h(rems(33.0)),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .px_4()
                            .py_12()
                            .at_container(px(672.0), |look| look.px_6().py_16())
                            .at_container(px(1024.0), |look| look.px_8()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .surface_brand()
                                    .relative()
                                    .mx_auto()
                                    .grid()
                                    .max_w(rems(72.0))
                                    .grid_cols(1)
                                    .gap_8()
                                    .rounded(theme().radius_2xl)
                                    .p_6()
                                    .at_container(px(672.0), |look| look.p_10())
                                    .at_container(px(768.0), |look| {
                                        look.grid_columns(&[Track::Fr(1.0), Track::UpTo(22.0)])
                                            .items_center()
                                            .gap_12()
                                    }),
                            )
                            .child(Wash::new())
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_6())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .max_w(rems(36.0))
                                                    .flex_col()
                                                    .gap_2(),
                                            )
                                            .child(
                                                html::tag()
                                                    .look(
                                                        Look::new()
                                                            .text_2xl()
                                                            .line_height(rems(2.0))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .balance()
                                                            .at_container(px(672.0), |look| {
                                                                look.text_3xl()
                                                                    .line_height(rems(2.25))
                                                            }),
                                                    )
                                                    .id(title_id)
                                                    .child(SECTION.title),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_base()
                                                            .line_height(rems(1.5)),
                                                    )
                                                    .child(SECTION.description),
                                            ),
                                    )
                                    .child(
                                        EmailForm::new(state.form)
                                            .email(state.email.clone())
                                            .attempts(state.attempts)
                                            .sent_to(state.sent_to.clone())
                                            .is_pressed(is_pressed)
                                            .on_type({
                                                let session = session.clone();
                                                move |value: String| {
                                                    session.act(CtaAction::Typed { value })
                                                }
                                            })
                                            .on_submit({
                                                let session = session.clone();
                                                move |_| session.act(CtaAction::Submitted)
                                            })
                                            .on_reset({
                                                let session = session.clone();
                                                move |_| session.act(CtaAction::Reset)
                                            }),
                                    )
                                    .child(
                                        div().look(Look::new().flex()).child(
                                            ReplayButton::new()
                                                .is_shown(can_replay)
                                                .on_replay({
                                                    let session = session.clone();
                                                    move |_| session.restart()
                                                })
                                                .label("Replay"),
                                        ),
                                    ),
                            )
                            .child(QueueCard::new(state.tasks.clone()).resolved(resolved)),
                    ),
            )
            .child(LiveRegion::new().message(message))
            .child(session.probe())
            .child(kept.probe())
    }
}

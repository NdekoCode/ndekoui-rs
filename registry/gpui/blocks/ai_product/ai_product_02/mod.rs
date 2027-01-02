pub mod ask_bar;
pub mod data;
pub mod figures;
pub mod needs_you;
pub mod quick_actions;
pub mod session;
pub mod trend_cards;

use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::ask_bar::AskBar;
use self::data::{PERSON, WORKSPACE};
use self::figures::Figures;
use self::needs_you::NeedsYou;
use self::quick_actions::QuickActions;
use self::session::{
    HomeAction, LOOP_AFTER_MS, initial, reducer, resting, script, waiting_count_of,
};
use self::trend_cards::{SpendCard, TasksCard};

pub struct AiProduct02 {
    key: Key,
}

component!(AiProduct02);
ndekoui_gpui::default_new!(AiProduct02);

#[allow(dead_code)]
impl AiProduct02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiProduct02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let kept = use_kept_height(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let has_rolled = use_signal(window, cx, || false);
        let is_in_view = session.is_in_view();
        use_reactive_effect(window, cx, (is_in_view,), {
            let has_rolled = has_rolled.clone();
            move |(is_in_view,)| {
                if is_in_view {
                    has_rolled.set(true);
                }
            }
        });
        let state = session.state();
        let pressed = session.pressed();
        let is_autoplaying = session.is_autoplaying();
        let is_rolled = has_rolled() || should_reduce_motion();
        let waiting = waiting_count_of(&state);
        let message = spoken_unless(is_autoplaying, &state.spoken);
        let can_replay = session.is_finished() && !is_autoplaying;
        let is_streaming = !should_reduce_motion();
        let is_ask_pressed = pressed == Some("ask");
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .min_h(rems(88.0))
                    .w_full()
                    .at_container(px(768.0), |look| look.min_h(rems(50.0))),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(64.0))
                            .flex_col()
                            .gap_5()
                            .px_4()
                            .py_6()
                            .at_container(px(672.0), |look| look.px_6().py_8()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_between()
                                    .gap_x_4()
                                    .gap_y_2(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().items_center().gap_2p5())
                                    .child(
                                        CompanyMark::new()
                                            .seed(WORKSPACE.name)
                                            .size(CompanyMarkSize::Lg),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().min_w_0().flex_col())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .truncate()
                                                            .text_lg()
                                                            .line_height(rems(1.75))
                                                            .font_weight(FontWeight::SEMIBOLD),
                                                    )
                                                    .child("Home"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .flex()
                                                            .items_center()
                                                            .gap_1p5()
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(WORKSPACE.name)
                                                    .child(
                                                        Badge::new()
                                                            .variant(BadgeVariant::Secondary)
                                                            .child("Illustrative"),
                                                    ),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_3())
                                    .child(
                                        ReplayButton::new()
                                            .is_shown(can_replay)
                                            .on_replay({
                                                let session = session.clone();
                                                move |_| session.restart()
                                            })
                                            .label("Replay"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .items_center()
                                                    .gap_2()
                                                    .text_size(px(13.0)),
                                            )
                                            .child(
                                                Avatar::new()
                                                    .look(Look::new().size_7())
                                                    .seed(PERSON.name),
                                            )
                                            .child(PERSON.name),
                                    ),
                            ),
                    )
                    .child(Figures::new().is_rolled(is_rolled).waiting(waiting as f64))
                    .child(
                        AskBar::new()
                            .question(state.question.clone())
                            .answer_id(state.answer_id)
                            .is_streaming(is_streaming)
                            .is_ask_pressed(is_ask_pressed)
                            .on_type({
                                let session = session.clone();
                                move |text: String| session.act(HomeAction::QuestionTyped(text))
                            })
                            .on_ask({
                                let session = session.clone();
                                move |_| session.act(HomeAction::Asked)
                            })
                            .on_pick({
                                let session = session.clone();
                                move |id| session.act(HomeAction::SuggestionPicked(id))
                            }),
                    )
                    .child(QuickActions::new())
                    .child(
                        div()
                            .look(Look::new().grid().gap_5().at_container(px(768.0), |look| {
                                look.grid_columns(&[Track::Fr(1.35), Track::Fr(1.0)])
                                    .items_start()
                            }))
                            .child(
                                NeedsYou::new(state.resolved.clone())
                                    .arrived(state.arrived)
                                    .waiting(waiting)
                                    .pressed(pressed)
                                    .on_act({
                                        let session = session.clone();
                                        move |id| session.act(HomeAction::Resolved(id))
                                    }),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_5())
                                    .child(SpendCard::new().is_rolled(is_rolled))
                                    .child(TasksCard::new().is_rolled(is_rolled)),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message.to_string()))
            .child(session.probe())
            .child(kept.probe())
    }
}

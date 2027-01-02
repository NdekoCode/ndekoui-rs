pub mod configure;
pub mod data;
pub mod review_panel;
pub mod session;
pub mod test_chat;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::{BotIcon, RocketIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::Button;
use crate::components::ui::chip::Chip;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::segments::{Segment, Segments};

use self::configure::Configure;
use self::review_panel::ReviewPanel;
use self::session::{
    ANSWER_MS, BuilderAction, BuilderState, PUBLISH_MS, PublishStatus, SAMPLE_MS, SAMPLE_TICKS,
    UPLOAD_STEP_MS, UPLOAD_STEPS, View, changes_of, next_sample_file_of, session, view_of,
};
use self::test_chat::TestChat;

fn section_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .gap_5()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .at_container(px(576.0), |look| look.p_5())
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn agent_tile_look() -> Look {
    Look::new()
        .gem_plate(theme().primary)
        .flex()
        .size_9()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
}

fn name_field_look() -> Look {
    Look::new()
        .mx_neg_1()
        .max_w_full()
        .min_w_24()
        .rounded(theme().radius_md)
        .bg(transparent_black())
        .px_1()
        .text_lg()
        .line_height(rems(1.75))
        .font_weight(FontWeight::SEMIBOLD)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn version_line_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_2()
        .gap_y_1()
        .text_xs()
        .line_height(rems(1.0))
}

fn view_segments() -> Vec<Segment> {
    let configure = View::Configure;
    let test = View::Test;
    vec![
        Segment::new(configure.value(), "Configure"),
        Segment::new(test.value(), "Test"),
    ]
}

fn draft_line_of(change_count: usize) -> String {
    if change_count == 0 {
        return String::from("No change to publish");
    }
    if change_count == 1 {
        return String::from("1 change in the draft");
    }
    format!("{change_count} changes in the draft")
}

fn publish_line_of(state: &BuilderState, draft_line: &str) -> String {
    if state.publish == PublishStatus::Done {
        return format!("Version {} is live", state.live_version);
    }
    if state.publish == PublishStatus::Failed {
        return String::from("Publishing failed. Nothing changed");
    }
    if state.publish == PublishStatus::Pending {
        return String::from("Publishing");
    }
    draft_line.to_string()
}

fn view_look_of(is_shown: bool) -> Look {
    if is_shown {
        return Look::new().block();
    }
    Look::new().hidden()
}

fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

pub struct AgentOps07 {
    key: Key,
}

component!(AgentOps07);
ndekoui_gpui::default_new!(AgentOps07);

#[allow(dead_code)]
impl AgentOps07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AgentOps07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session());
        let timeouts = use_timeouts(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let state = session.state();
        let pressed = session.pressed();
        let is_in_view = session.is_in_view();
        let is_autoplaying = session.is_autoplaying();
        let change_count = changes_of(&state).len();
        let draft_line = draft_line_of(change_count);
        let publish_line = publish_line_of(&state, &draft_line);
        let message = spoken_unless(is_autoplaying, &publish_line).to_string();
        let is_finished = session.is_finished();
        let can_replay = is_finished && !is_autoplaying;
        let is_configuring = state.view == View::Configure;
        let configure_look = view_look_of(is_configuring);
        let test_look = view_look_of(!is_configuring);
        let page_inert = inert_of(state.is_review_open);
        let live_version = f64::from(state.live_version);
        let is_review_pressed = pressed == Some("review");
        let review_look = pressed_solid_of(is_review_pressed);
        let next_file = next_sample_file_of(&state);
        let act = {
            let session = session.clone();
            move |action: BuilderAction| session.act(action)
        };
        let pick_view = {
            let session = session.clone();
            move |value: String| {
                let Some(picked) = view_of(&value) else {
                    return;
                };
                session.act(BuilderAction::View(picked));
            }
        };
        let add_file = {
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |_: ()| {
                let Some(file) = next_file else {
                    return;
                };
                session.act(BuilderAction::FileAdded);
                let id = file.id;
                let mut delay = 0;
                for progress in UPLOAD_STEPS {
                    delay += u64::from(UPLOAD_STEP_MS);
                    let report = {
                        let id = id;
                        let session = session.clone();
                        move || session.act(BuilderAction::FileProgress { id, progress })
                    };
                    timeouts.schedule(report, delay);
                }
            }
        };
        let send = {
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |_: ()| {
                session.act(BuilderAction::ChatSent);
                let answer = {
                    let session = session.clone();
                    move || session.act(BuilderAction::Answered)
                };
                timeouts.schedule(answer, u64::from(ANSWER_MS));
            }
        };
        let open_review = {
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |_: ClickEvent| {
                session.act(BuilderAction::ReviewOpened);
                let mut delay = 0;
                for _ in 0..SAMPLE_TICKS {
                    delay += u64::from(SAMPLE_MS);
                    let tick = {
                        let session = session.clone();
                        move || session.act(BuilderAction::SampleRan)
                    };
                    timeouts.schedule(tick, delay);
                }
                focus_later("[data-review-first]");
            }
        };
        let close_review = {
            let session = session.clone();
            move |_: ()| {
                session.act(BuilderAction::ReviewClosed);
                focus_later("[data-review]");
            }
        };
        let publish = {
            let session = session.clone();
            move |_: ()| {
                session.act(BuilderAction::Publish);
                let settle = {
                    let session = session.clone();
                    move || {
                        session.act(BuilderAction::PublishSettled);
                        focus_later("[data-review-first]");
                    }
                };
                timeouts.schedule(settle, u64::from(PUBLISH_MS));
            }
        };

        ClockGate::new().is_active(is_in_view).child(
            div()
                .look(
                    Look::new()
                        .bg(theme().background)
                        .text_color(theme().foreground)
                        .container()
                        .relative()
                        .h(vh(100.0))
                        .min_h(rems(44.0))
                        .w_full()
                        .overflow_hidden(),
                )
                .child(
                    html::tag()
                        .look(Look::new().h_full().overflow_y_scroll())
                        .inert(page_inert.is_some())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .mx_auto()
                                        .flex()
                                        .max_w(rems(42.0))
                                        .flex_col()
                                        .gap_3()
                                        .p_4()
                                        .at_container(px(768.0), |look| look.p_8()),
                                )
                                .child(
                                    div()
                                        .look(section_look())
                                        .role(Role::Region)
                                        .aria_label("Agent")
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .flex_wrap()
                                                        .items_center()
                                                        .gap_x_3()
                                                        .gap_y_3(),
                                                )
                                                .child(
                                                    div()
                                                        .look(agent_tile_look())
                                                        .data("aria-hidden", true)
                                                        .child(
                                                            BotIcon::new()
                                                                .look(Look::new().size_5()),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .flex()
                                                                .min_w_40()
                                                                .flex_1()
                                                                .flex_col()
                                                                .gap_1(),
                                                        )
                                                        .child(
                                                            html::input()
                                                                .look(name_field_look())
                                                                .value(state.name.clone())
                                                                .aria_label("Agent name")
                                                                .on_input({
                                                                    let session = session.clone();
                                                                    move |event| {
                                                                        session.act(
                                                                            BuilderAction::Named(
                                                                                event.value(),
                                                                            ),
                                                                        )
                                                                    }
                                                                }),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(version_line_look())
                                                                .child(
                                                                    Chip::new()
                                                                        .color(theme().success)
                                                                        .child(
                                                                            MotionNumber::new()
                                                                                .value(live_version)
                                                                                .prefix("v"),
                                                                        )
                                                                        .child("live"),
                                                                )
                                                                .child(
                                                                    WordRoll::new()
                                                                        .text(draft_line),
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
                                                        .label("Replay the setup"),
                                                )
                                                .child(
                                                    Button::new()
                                                        .look(review_look)
                                                        .r#type("button")
                                                        .data("review", true)
                                                        .on_click(open_review)
                                                        .child(RocketIcon::new())
                                                        .child("Publish"),
                                                ),
                                        )
                                        .child(
                                            Segments::new()
                                                .look(
                                                    Look::new()
                                                        .w_full()
                                                        .at_container(px(384.0), |look| {
                                                            look.w_56()
                                                        }),
                                                )
                                                .value(state.view.value())
                                                .segments(view_segments())
                                                .on_value_change(pick_view)
                                                .label("View"),
                                        )
                                        .child(
                                            AnimatedSize::new()
                                                .child(
                                                    div().look(configure_look).child(
                                                        Configure::new(state.clone())
                                                            .pressed(pressed)
                                                            .on_action(act)
                                                            .on_add_file(add_file),
                                                    ),
                                                )
                                                .child(
                                                    div().look(test_look).child(
                                                        TestChat::new(state.turns.clone())
                                                            .agent_name(state.name.clone())
                                                            .draft(state.draft.clone())
                                                            .is_answering(state.is_answering)
                                                            .is_active(is_in_view)
                                                            .should_reduce_motion(
                                                                should_reduce_motion(),
                                                            )
                                                            .pressed(pressed)
                                                            .on_draft_change({
                                                                let session = session.clone();
                                                                move |text: String| {
                                                                    session.act(
                                                                        BuilderAction::ChatTyped(
                                                                            text,
                                                                        ),
                                                                    )
                                                                }
                                                            })
                                                            .on_send(send),
                                                    ),
                                                ),
                                        ),
                                ),
                        ),
                )
                .child(
                    ReviewPanel::new(state.clone())
                        .pressed(pressed)
                        .on_publish(publish)
                        .on_close(close_review),
                )
                .child(LiveRegion::new().message(message))
                .child(session.probe()),
        )
    }
}

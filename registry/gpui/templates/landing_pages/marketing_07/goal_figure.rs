use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_reactive_cleanup_effect};
use ndekoui_gpui::motion::{
    EASE_IN_OUT, InViewOptions, Target, Transition, use_entrance, use_in_view_within,
    use_moving_look,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::confetti::{ConfettiOptions, confetti, confetti_origin};
use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::settle::SettleItem;

use super::data::GOAL;
use super::pop_shape::{PopShape, ShapeKind};
use super::reveal::Reveal;

const SEEN_AMOUNT: f64 = 0.6;

const LANDING_MS: u64 = 150;

const BURST_MS: u64 = 700;

const CONFETTI_COLORS: &[&str] = &[
    "var(--primary)",
    "var(--series-2)",
    "var(--series-3)",
    "var(--series-4)",
    "var(--series-5)",
];

const DROP: Transition = Transition::tween(0.55, EASE_OUT_STRONG);

const FADE: Transition = Transition::tween(0.2, EASE_IN_OUT);

fn target_of(has_dropped: bool, fades: bool) -> Target {
    let rest = Target {
        opacity: Some(1.0),
        y: Some(0.0),
        scale: Some(1.0),
        ..Target::NONE
    };
    if has_dropped {
        return rest;
    }
    if fades {
        return Target {
            opacity: Some(0.0),
            ..rest
        };
    }
    Target {
        opacity: Some(0.0),
        y: Some(-56.0),
        scale: Some(1.04),
        ..Target::NONE
    }
}

fn transition_of(fades: bool) -> Transition {
    if fades {
        return FADE;
    }
    DROP
}

fn burst_from(origin: String) {
    let options = ConfettiOptions {
        particle_count: 80,
        origin: Some(origin),
        spread: 100.0,
        velocity: 34.0,
        colors: CONFETTI_COLORS,
        ..ConfettiOptions::default()
    };
    confetti(options);
}

struct Figure {
    key: Key,
    is_in_view: bool,
    value: f64,
    origin: String,
}

component!(Figure);

impl Figure {
    #[track_caller]
    pub fn new(origin: String) -> Self {
        Self {
            key: Key::here(),
            is_in_view: false,
            value: 0.0,
            origin,
        }
    }

    pub fn is_in_view(mut self, is_in_view: bool) -> Self {
        self.is_in_view = is_in_view;
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }
}

impl RenderOnce for Figure {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_in_view,
            value,
            origin,
            ..
        } = self;

        let has_entered = use_entrance(window, cx)();
        let has_dropped = is_in_view && has_entered;
        let fades = use_prefers_reduced_motion(window, cx)();
        let target = target_of(has_dropped, fades);
        let transition = transition_of(fades);
        let motion = use_moving_look(window, cx, &target, &transition, 0.0, fades);
        div()
            .look(cn([
                Look::new()
                    .text_size(rems(3.75))
                    .line_height(relative(1.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .tabular()
                    .at_container(px(672.0), |look| {
                        look.text_size(rems(6.0)).line_height(relative(1.0))
                    }),
                motion,
            ]))
            .child(confetti_origin(origin))
            .child(MotionNumber::new().value(value).prefix("$"))
    }
}

pub struct GoalFigure {
    key: Key,
}

component!(GoalFigure);
ndekoui_gpui::default_new!(GoalFigure);

#[allow(dead_code)]
impl GoalFigure {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for GoalFigure {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let origin = use_id(window, cx);
        let options = InViewOptions {
            amount: SEEN_AMOUNT,
            once: true,
            ..InViewOptions::default()
        };
        let view = use_in_view_within(window, cx, options);
        let has_seen = view.is_in_view();
        let value = use_signal(window, cx, || 0.0);
        let round = use_signal(window, cx, || 0_u32);
        let burst_origin = origin.clone();
        let deps = (round(), has_seen);
        use_reactive_cleanup_effect(window, cx, deps, move |(_, has_seen)| {
            if !has_seen {
                return;
            }
            let landing = start_timeout(move || value.set(GOAL.figure), LANDING_MS);
            let origin = burst_origin.clone();
            let burst = start_timeout(move || burst_from(origin), BURST_MS);
            on_cleanup(move || landing.clear());
            on_cleanup(move || burst.clear());
        });
        let replay = move |_| {
            value.set(0.0);
            *round.write() += 1;
        };
        let has_landed = value() > 0.0;
        div()
            .look(
                Look::new()
                    .relative()
                    .overflow_x_clip()
                    .px_4()
                    .py_16()
                    .at_container(px(384.0), |look| look.px_6().py_24())
                    .at_container(px(1024.0), |look| look.px_8()),
            )
            .child(
                PopShape::new(ShapeKind::Pill, SeriesSlot::Five).look(
                    Look::new()
                        .top_12()
                        .left_4()
                        .h_6()
                        .w_16()
                        .rotate(-12.0)
                        .at_container(px(768.0), |look| look.top_20().left_24().h_8().w_24()),
                ),
            )
            .child(
                PopShape::new(ShapeKind::Circle, SeriesSlot::One)
                    .look(
                        Look::new()
                            .right_6()
                            .bottom_16()
                            .size_10()
                            .at_container(px(768.0), |look| {
                                look.right(rems(7.0)).bottom_24().size(rems(3.5))
                            }),
                    )
                    .delay(0.1),
            )
            .child(
                Reveal::new()
                    .look(Look::new().mx_auto().max_w(rems(48.0)))
                    .group_look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_6()
                            .text_center(),
                    )
                    .child(
                        SettleItem::new()
                            .look(Look::new().flex().flex_col().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .at_container(px(672.0), |look| {
                                                look.text_3xl().line_height(rems(2.25))
                                            }),
                                    )
                                    .child(GOAL.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .mx_auto()
                                            .max_w(rems(36.0))
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(GOAL.description),
                            ),
                    )
                    .child(
                        SettleItem::new().child(
                            div()
                                .look(Look::new().flex().flex_col().items_center().gap_3())
                                .child(view.probe())
                                .child(
                                    Figure::new(origin)
                                        .key(round.to_string())
                                        .is_in_view(has_seen)
                                        .value(value()),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_sm()
                                                .line_height(rems(1.25)),
                                        )
                                        .child(GOAL.caption),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(GOAL.note),
                                )
                                .child(
                                    ReplayButton::new()
                                        .is_shown(has_landed)
                                        .on_replay(replay)
                                        .label(GOAL.replay),
                                ),
                        ),
                    ),
            )
    }
}

use gpui::Role;
use ndekoui_gpui::motion::{PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::wash::Wash;

use super::data::Plan;
use super::volume_model::{PRICE_FORMAT, cost_of, format_price, format_rate, format_volume};

fn card_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .flex_col()
        .gap_5()
        .rounded(theme().radius_xl)
        .p_5()
        .transition(Moves::MOVE | Moves::SHADOW, 300, Curve::OutStrong)
}

fn resting_surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn lifted_surface_look() -> Look {
    Look::new().surface_brand().translate_y(rems(-0.25))
}

const CHIP_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

const CHIP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.95),
    ..Target::NONE
};

const CHIP_FADE: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const CHIP_TRANSITION: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const fn chip_motion_of(hidden: Target) -> PresenceMotion {
    PresenceMotion {
        initial: hidden,
        animate: CHIP_SHOWN,
        exit: hidden,
        transition: CHIP_TRANSITION,
        delay: 0.0,
        exit_transition: CHIP_TRANSITION,
        exit_delay: 0.0,
    }
}

const CHIP_MOTION: PresenceMotion = chip_motion_of(CHIP_HIDDEN);

const CHIP_FADE_MOTION: PresenceMotion = chip_motion_of(CHIP_FADE);

fn surface_of(is_cheapest: bool) -> Look {
    if is_cheapest {
        return lifted_surface_look();
    }
    resting_surface_look()
}

fn action_variant_of(is_cheapest: bool) -> ButtonVariant {
    if is_cheapest {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

fn chip_motion_for(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return CHIP_FADE_MOTION;
    }
    CHIP_MOTION
}

pub struct PlanCard {
    key: Key,
    plan: &'static Plan,
    volume: f64,
    is_cheapest: bool,
}

component!(PlanCard);

#[allow(dead_code)]
impl PlanCard {
    #[track_caller]
    pub fn new(plan: &'static Plan) -> Self {
        Self {
            key: Key::here(),
            plan,
            volume: 0.0,
            is_cheapest: false,
        }
    }

    pub fn volume(mut self, volume: f64) -> Self {
        self.volume = volume;
        self
    }

    pub fn is_cheapest(mut self, is_cheapest: bool) -> Self {
        self.is_cheapest = is_cheapest;
        self
    }
}

impl RenderOnce for PlanCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            plan,
            volume,
            is_cheapest,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let cost = cost_of(plan, volume);
        let price = cost.round();
        let base_price = format_price(plan.base_price);
        let included = format_volume(plan.included_requests);
        let rate = format_rate(plan.price_per_thousand);
        let chip_motion = chip_motion_for(should_reduce_motion());
        let chip_presence = use_presence(window, cx, is_cheapest, chip_motion);
        let surface = surface_of(is_cheapest);
        let own_card_look = cn([card_look(), surface]);
        div()
            .look(own_card_look)
            .child(Wash::new().is_shown(is_cheapest))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_h_5()
                                    .items_center()
                                    .justify_between()
                                    .gap_2(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(plan.name),
                            )
                            .when(chip_presence.is_mounted(), |parent| {
                                parent.child(
                                    div()
                                        .look(cn([Look::new().flex(), chip_presence.look()]))
                                        .child(Chip::new().child("Cheapest for you"))
                                        .carried(chip_presence),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(plan.summary),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_baseline().gap_1p5())
                    .child(
                        MotionNumber::new()
                            .look(
                                Look::new()
                                    .text_size(rems(2.25))
                                    .line_height(rems(2.5))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .value(price)
                            .format(PRICE_FORMAT),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child("a month"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .flex_col()
                            .gap_1()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .role(Role::List)
                    .child(div().child(format!("{base_price} base price")))
                    .child(div().child(format!("{included} requests included")))
                    .child(div().child(format!("{rate} per 1,000 after that"))),
            )
            .child(
                Button::new()
                    .look(Look::new().mt_auto())
                    .size(ButtonSize::Lg)
                    .variant(action_variant_of(is_cheapest))
                    .href("#")
                    .child(plan.action),
            )
    }
}

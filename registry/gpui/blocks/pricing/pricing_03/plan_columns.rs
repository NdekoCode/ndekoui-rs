use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{Transition, TravelGroup, use_travel};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::motion_presets::INSTANT;
use crate::components::ui::wash::Wash;

use super::data::{BillingPeriod, PLANS, Plan};
use super::pricing_model::{MONEY_FORMAT, format_rate, seat_price_of};

const GLIDE: Transition = Transition::spring(0.45, 0.0);

fn column_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .relative()
        .flex()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_4()
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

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

struct FitMarker {
    key: Key,
    marker: TravelGroup,
    glide: Transition,
}

component!(FitMarker);

impl FitMarker {
    #[track_caller]
    pub fn new(marker: TravelGroup, glide: Transition) -> Self {
        Self {
            key: Key::here(),
            marker,
            glide,
        }
    }
}

impl RenderOnce for FitMarker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { marker, glide, .. } = self;

        let travel = use_travel(window, cx, marker, glide);
        div()
            .look(
                Look::new()
                    .surface_brand()
                    .absolute()
                    .inset_0()
                    .z(-10)
                    .rounded(theme().radius_xl),
            )
            .data("aria-hidden", true)
            .child(Wash::new())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().primary_ink)
                            .absolute()
                            .right_4()
                            .top_4()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Fits"),
            )
            .carried(travel)
    }
}

struct PlanColumn {
    key: Key,
    plan: &'static Plan,
    period: BillingPeriod,
    fit: &'static Plan,
    marker: TravelGroup,
    glide: Transition,
}

component!(PlanColumn);

impl PlanColumn {
    #[track_caller]
    pub fn new(
        plan: &'static Plan,
        period: BillingPeriod,
        fit: &'static Plan,
        marker: TravelGroup,
        glide: Transition,
    ) -> Self {
        Self {
            key: Key::here(),
            plan,
            period,
            fit,
            marker,
            glide,
        }
    }
}

impl RenderOnce for PlanColumn {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            plan,
            period,
            fit,
            marker,
            glide,
            ..
        } = self;

        let is_fit = fit.id == plan.id;
        let seat_price = seat_price_of(plan, period);
        let extra_hour_price = format_rate(plan.price_per_extra_hour);
        let hours_text = format!("{} hours included per seat", plan.included_hours_per_seat);
        let extra_text = format!("{extra_hour_price} per extra hour");
        let seats_text = format!("Up to {} seats", plan.max_seats);
        html::tag()
            .look(column_look())
            .when_some(current_of(is_fit), |parent, text| parent.aria_current(text))
            .when(is_fit, |parent| parent.child(FitMarker::new(marker, glide)))
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(plan.name)
                    .when(is_fit, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().sr_only())
                                .child(", fits your numbers"),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().items_baseline().gap_1p5())
                    .child(
                        MotionNumber::new()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .value(seat_price)
                            .format(MONEY_FORMAT),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("per seat a month"),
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
                    .child(div().child(hours_text))
                    .child(div().child(extra_text))
                    .child(div().child(seats_text)),
            )
    }
}

pub struct PlanColumns {
    key: Key,
    period: BillingPeriod,
    fit: &'static Plan,
    marker: TravelGroup,
}

component!(PlanColumns);

#[allow(dead_code)]
impl PlanColumns {
    #[track_caller]
    pub fn new(period: BillingPeriod, fit: &'static Plan, marker: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            period,
            fit,
            marker,
        }
    }
}

impl RenderOnce for PlanColumns {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            period,
            fit,
            marker,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let glide = glide_of(should_reduce_motion());
        div()
            .look(
                Look::new()
                    .grid()
                    .gap_2()
                    .at_container(px(576.0), |look| look.grid_cols(3)),
            )
            .role(Role::List)
            .aria_label("Plans")
            .children(
                PLANS
                    .iter()
                    .map(|plan| PlanColumn::new(plan, period, fit, marker, glide).key(plan.id)),
            )
    }
}

use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::switch::Switch;

use super::data::{PLANS, Plan, Step, bill_line_of, filled_count_of, plan_of, price_of};
use super::parts::StepTitle;
use super::session::Session;
use super::steps::BackButton;

fn plan_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .cursor_pointer()
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .transition(
            Moves::COLORS | Moves::SHADOW | Moves::MOVE,
            150,
            Curve::Default,
        )
        .hover(|look| look.ring_color(theme().foreground.opacity(0.2)))
        .active(|look| look.scale(0.99))
        .has_data("checked", |look| {
            look.bg(theme().primary.opacity(0.05))
                .ring_color(theme().primary.opacity(0.5))
        })
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .motion_reduce(|look| look.active(|look| look.scale(1.0)))
}

struct PlanCard {
    key: Key,
    plan: &'static Plan,
    is_yearly: bool,
}

component!(PlanCard);

impl PlanCard {
    #[track_caller]
    pub fn new(plan: &'static Plan) -> Self {
        Self {
            key: Key::here(),
            plan,
            is_yearly: false,
        }
    }

    pub fn is_yearly(mut self, is_yearly: bool) -> Self {
        self.is_yearly = is_yearly;
        self
    }
}

impl RenderOnce for PlanCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            plan, is_yearly, ..
        } = self;

        let price = price_of(plan, is_yearly);
        html::label()
            .look(plan_look())
            .child(
                div()
                    .look(Look::new().flex().items_start().justify_between().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_0p5())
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
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(plan.line),
                            ),
                    )
                    .child(RadioGroupItem::new().value(plan.id)),
            )
            .child(
                div()
                    .look(Look::new().flex().items_baseline().gap_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .child(
                                Swap::new()
                                    .swap_key(price.to_string())
                                    .content(move || format!("${price}")),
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
                            .child("a person, a month"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .children(plan.features.into_iter().map(|feature| {
                        div()
                            .id(feature)
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                CheckIcon::new().look(
                                    Look::new().text_color(theme().muted_foreground).size_3p5(),
                                ),
                            )
                            .child(feature)
                    })),
            )
    }
}

pub struct PlanStep {
    key: Key,
    session: Session,
}

roots!(PlanStep);

#[allow(dead_code)]
impl PlanStep {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderRoots for PlanStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { session, .. } = self;

        let plan = session.plan;
        let is_yearly = session.is_yearly;
        let people = filled_count_of(&session.invites.read()) + 1;
        let chosen = plan_of(&plan.read());
        let bill_line = bill_line_of(chosen, is_yearly(), people);
        Roots::new()
            .child(
                StepTitle::new()
                    .title("Pick a plan")
                    .takes_focus(true)
                    .child("Illustrative prices. You can change plan at any time."),
            )
            .child(
                html::label()
                    .look(
                        Look::new()
                            .flex()
                            .w_fit()
                            .cursor_pointer()
                            .items_center()
                            .gap_2p5()
                            .text_size(px(13.0)),
                    )
                    .child(
                        Switch::new()
                            .checked(is_yearly())
                            .on_checked_change({ move |next: bool| is_yearly.set(next) }),
                    )
                    .child("Pay by the year and save on each month"),
            )
            .child(
                RadioGroup::new()
                    .look(Look::new().grid().gap_3().sm(|look| look.grid_cols(2)))
                    .aria_label("Plan")
                    .value(plan())
                    .on_value_change(move |next: String| plan.set(next))
                    .children(
                        PLANS.iter().map(|option| {
                            PlanCard::new(option).key(option.id).is_yearly(is_yearly())
                        }),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .tabular(),
                    )
                    .child(bill_line),
            )
            .child(
                div()
                    .look(Look::new().flex().gap_2())
                    .child(BackButton::new(session, Step::Invite))
                    .child(
                        Button::new()
                            .look(Look::new().min_w_0().flex_1())
                            .size(ButtonSize::Lg)
                            .on_click(move |_| session.prepare())
                            .child(format!("Start with {}", chosen.name)),
                    ),
            )
    }
}

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{MinusIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::segments::{Segment, Segments};

use super::model::{Billing, Order, PLANS, Plan, money_of};

fn plan_look() -> Look {
    Look::new()
        .flex()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3()
        .py_3()
        .transition(Moves::COLORS, 150, Curve::Default)
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn plan_look_of(is_chosen: bool) -> Look {
    if is_chosen {
        return Look::new().bg(theme().primary.opacity(0.1));
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn cycle_of(is_yearly: bool) -> &'static str {
    if is_yearly {
        return "yearly";
    }
    "monthly"
}

struct PlanRow {
    key: Key,
    plan: Plan,
    billing: Signal<Billing>,
}

component!(PlanRow);

impl PlanRow {
    #[track_caller]
    pub fn new(plan: Plan, billing: Signal<Billing>) -> Self {
        Self {
            key: Key::here(),
            plan,
            billing,
        }
    }
}

impl RenderOnce for PlanRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { plan, billing, .. } = self;

        let draft = billing.read().draft;
        let is_current = billing.read().is_current(plan);
        let is_chosen = draft.plan == plan;
        let price = money_of(Order { plan, ..draft }.seat_cents());
        html::label()
            .look(cn([plan_look(), plan_look_of(is_chosen)]))
            .child(
                RadioGroupItem::new()
                    .value(plan.label())
                    .aria_label(plan.label()),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(plan.label())
                            .when(is_current, |parent| {
                                parent.child(
                                    Badge::new().variant(BadgeVariant::Secondary).child("Yours"),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .block()
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(plan.hint()),
                    ),
            )
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .flex_shrink_0()
                            .text_right()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .tabular(),
                    )
                    .child(price)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .block()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::NORMAL),
                            )
                            .child("each seat"),
                    ),
            )
    }
}

pub struct OrderForm {
    key: Key,
    billing: Signal<Billing>,
}

component!(OrderForm);

#[allow(dead_code)]
impl OrderForm {
    #[track_caller]
    pub fn new(billing: Signal<Billing>) -> Self {
        Self {
            key: Key::here(),
            billing,
        }
    }
}

impl RenderOnce for OrderForm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { billing, .. } = self;

        let billing = billing;
        let draft = billing.read().draft;
        let can_add = billing.read().can_add_seat();
        let can_remove = billing.read().can_remove_seat();
        let is_paying = billing.read().is_paying;
        html::tag()
            .look(Look::new().flex().flex_col().gap_5())
            .inert(is_paying)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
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
                            .child("Plan"),
                    )
                    .child(
                        Segments::new()
                            .label("Paid")
                            .value(cycle_of(draft.is_yearly))
                            .segments(vec![
                                Segment::new("monthly", "Monthly"),
                                Segment::new("yearly", "Yearly, 20% less"),
                            ])
                            .on_value_change({
                                let billing = billing.clone();
                                move |id: String| {
                                    billing.write().draft.is_yearly = id == "yearly";
                                }
                            }),
                    ),
            )
            .child(
                RadioGroup::new()
                    .look(Look::new().mx_neg_3().flex().flex_col().gap_0p5())
                    .value(draft.plan.label())
                    .aria_label("Plan")
                    .on_value_change({
                        let billing = billing.clone();
                        move |label: String| {
                            if let Some(plan) = Plan::named(&label) {
                                billing.write().draft.plan = plan;
                            }
                        }
                    })
                    .children(
                        PLANS
                            .into_iter()
                            .map(|plan| PlanRow::new(plan, billing).key(plan.label())),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        div()
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Seats"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("6 people use one today"),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1())
                            .role(Role::Group)
                            .aria_label("Seats")
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::IconSm)
                                    .disabled(!can_remove)
                                    .aria_label("Remove a seat")
                                    .on_click({
                                        let billing = billing.clone();
                                        move |_| billing.write().remove_seat()
                                    })
                                    .child(MinusIcon::new()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .w_10()
                                            .text_center()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .tabular(),
                                    )
                                    .child(draft.seats.to_string()),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::IconSm)
                                    .disabled(!can_add)
                                    .aria_label("Add a seat")
                                    .on_click(move |_| billing.write().add_seat())
                                    .child(PlusIcon::new()),
                            ),
                    ),
            )
    }
}

pub struct Summary {
    key: Key,
    billing: Signal<Billing>,
}

component!(Summary);

#[allow(dead_code)]
impl Summary {
    #[track_caller]
    pub fn new(billing: Signal<Billing>) -> Self {
        Self {
            key: Key::here(),
            billing,
        }
    }
}

impl RenderOnce for Summary {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { billing, .. } = self;

        let billing = billing;
        let draft = billing.read().draft;
        let is_changed = billing.read().is_changed();
        let is_paying = billing.read().is_paying;
        let lines = billing.read().lines();
        let due = money_of(billing.read().due());
        let pay_label = billing.read().pay_label();
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_lg)
                    .p_4(),
            )
            .child(
                div()
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Each month"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .child(money_of(draft.month_cents())),
                    ),
            )
            .map(|parent| {
                if is_changed {
                    return parent
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_col()
                                        .gap_2()
                                        .text_size(px(13.0))
                                        .transition(Moves::OPACITY, 200, Curve::Default)
                                        .starting(|look| look.opacity(0.0)),
                                )
                                .children(
                                    lines
                                        .into_iter()
                                        .map(|(label, cents)| {
                                            div()
                                                .id(label)
                                                .look(Look::new().flex().justify_between().gap_3())
                                                .child(
                                                    div()
                                                        .look(Look::new().text_color(theme().muted_foreground))
                                                        .child(label),
                                                )
                                                .child(
                                                    div().look(Look::new().tabular()).child(money_of(cents)),
                                                )
                                        }),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .justify_between()
                                                .gap_3()
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(div().child("Due today"))
                                        .child(div().look(Look::new().tabular()).child(due)),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_1p5())
                                .child(
                                    Button::new()
                                        .disabled(is_paying)
                                        .aria_busy(is_paying)
                                        .on_click({
                                            let billing = billing.clone();
                                            move |_| billing.write().pay()
                                        })
                                        .child(pay_label),
                                )
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .disabled(is_paying)
                                        .on_click(move |_| billing.write().discard())
                                        .child("Keep my plan"),
                                ),
                        );
                }
                parent
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                "Next payment on 1 January. Change the plan or the seats to see what is due today.",
                            ),
                    )
            })
    }
}

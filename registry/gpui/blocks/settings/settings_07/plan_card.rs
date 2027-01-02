use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::radio_group::{Radio as RadioPrimitive, RadioGroup as RadioGroupPrimitive};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::wash::Wash;

use super::data::{PLANS, Plan, PlanId, RENEWAL_DATE, RENEWAL_DAY};
use super::session::{BillingState, is_too_small, plan_of};
use super::settings_frame::surface_look;

const WHOLE_DOLLARS: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

fn plan_radio_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_md)
        .px_3()
        .py_2p5()
        .text_left()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("disabled", |look| look.cursor_not_allowed().opacity(0.5))
}

fn thumb_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.07))
        .ring(theme().hairline, theme().primary.opacity(0.3))
        .absolute()
        .inset_0()
        .rounded(theme().radius_md)
}

#[derive(Clone, PartialEq)]
struct PlanStatus {
    key: &'static str,
    label: String,
    variant: BadgeVariant,
}

fn status_of(is_cancelling: bool) -> PlanStatus {
    if is_cancelling {
        return PlanStatus {
            key: "cancelling",
            label: format!("Cancels on {RENEWAL_DAY}"),
            variant: BadgeVariant::Warning,
        };
    }
    PlanStatus {
        key: "active",
        label: "Active".to_string(),
        variant: BadgeVariant::Success,
    }
}

fn renewal_line_of(is_cancelling: bool, plan: Plan) -> String {
    let is_free = plan.price == 0;
    if is_free {
        return format!("{} seats, free, nothing to renew", plan.seats);
    }
    if is_cancelling {
        return format!("Ends on {RENEWAL_DATE}, then moves to Starter. Nothing more is charged");
    }
    format!("{} seats · Renews on {RENEWAL_DATE}", plan.seats)
}

fn whole_dollars_of(amount: u32) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &WHOLE_DOLLARS);
    let Ok(format) = format else {
        return amount.to_string();
    };
    format.format(f64::from(amount))
}

fn price_line_of(plan: Plan) -> String {
    if plan.price == 0 {
        return "Free".to_string();
    }
    let price = whole_dollars_of(plan.price);
    format!("{price} a month")
}

fn switch_labels_of(picked: Plan) -> MorphLabels {
    let idle = format!("Switch to {}", picked.name);
    MorphLabels::new(idle, "Switching", "Switched")
}

fn switch_state_of(is_switching: bool) -> MorphState {
    if is_switching {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn plan_line_of(plan: Plan, is_blocked: bool, seats_used: f64) -> String {
    if is_blocked {
        return format!("{seats_used} seats in use");
    }
    format!("{} seats. {}", plan.seats, plan.line)
}

fn end_label_of(is_cancelling: bool) -> &'static str {
    if is_cancelling {
        return "Resume subscription";
    }
    "Cancel subscription"
}

fn end_expanded_of(is_cancelling: bool, is_confirming: bool) -> Option<String> {
    if is_cancelling {
        return None;
    }
    Some(is_confirming.to_string())
}

fn end_look_of(is_cancelling: bool, pressed: Option<&'static str>) -> Look {
    if is_cancelling {
        let is_resume_pressed = pressed == Some("resume");
        return cn([
            Look::new().text_color(theme().primary_ink),
            pressed_quiet_of(is_resume_pressed),
        ]);
    }
    let is_cancel_pressed = pressed == Some("cancel");
    cn([
        Look::new().text_color(theme().destructive_ink),
        pressed_quiet_of(is_cancel_pressed),
    ])
}

struct Thumb {
    key: Key,
    group: TravelGroup,
    transition: Transition,
}

component!(Thumb);

impl Thumb {
    #[track_caller]
    pub fn new(group: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            group,
            transition,
        }
    }
}

impl RenderOnce for Thumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            group, transition, ..
        } = self;

        let thumb = use_travel(window, cx, group, transition);
        div()
            .look(thumb_look())
            .data("aria-hidden", true)
            .carried(thumb)
    }
}

struct PlanRadio {
    key: Key,
    plan: Plan,
    picked_id: PlanId,
    current_id: PlanId,
    seats_used: f64,
    thumb: TravelGroup,
    travel: Transition,
}

component!(PlanRadio);

impl PlanRadio {
    #[track_caller]
    pub fn new(
        plan: Plan,
        picked_id: PlanId,
        current_id: PlanId,
        thumb: TravelGroup,
        travel: Transition,
    ) -> Self {
        Self {
            key: Key::here(),
            plan,
            picked_id,
            current_id,
            seats_used: 0.0,
            thumb,
            travel,
        }
    }

    pub fn seats_used(mut self, seats_used: f64) -> Self {
        self.seats_used = seats_used;
        self
    }
}

impl RenderOnce for PlanRadio {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            plan,
            picked_id,
            current_id,
            seats_used,
            thumb,
            travel,
            ..
        } = self;

        let id = plan.id;
        let is_blocked = is_too_small(id, seats_used);
        let is_picked = picked_id == id;
        let is_current = current_id == id;
        let line = plan_line_of(plan, is_blocked, seats_used);
        let price_line = price_line_of(plan);
        RadioPrimitive::new()
            .look(plan_radio_look())
            .value(id.value())
            .disabled(is_blocked)
            .data(format!("plan={}", id.value()), true)
            .when(is_picked, |parent| parent.child(Thumb::new(thumb, travel)))
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .flex_col()
                            .gap_0p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_x_2()
                                    .gap_y_1()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(plan.name)
                            .when(is_current, |parent| {
                                parent.child(
                                    Badge::new()
                                        .variant(BadgeVariant::Secondary)
                                        .child("Current"),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(line),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .flex_shrink_0()
                            .text_size(px(13.0))
                            .tabular(),
                    )
                    .child(price_line),
            )
    }
}

struct PlanChooser {
    key: Key,
    state: BillingState,
    on_pick: EventHandler<PlanId>,
    on_switch: EventHandler<()>,
    on_close: EventHandler<()>,
}

component!(PlanChooser);

impl PlanChooser {
    #[track_caller]
    pub fn new(state: BillingState) -> Self {
        Self {
            key: Key::here(),
            state,
            on_pick: Callback::new(|_| {}),
            on_switch: Callback::new(|_| {}),
            on_close: Callback::new(|_| {}),
        }
    }

    pub fn on_pick(mut self, on_pick: impl Fn(PlanId) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }

    pub fn on_switch(mut self, on_switch: impl Fn(()) + 'static) -> Self {
        self.on_switch = Callback::new(on_switch);
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }
}

impl RenderOnce for PlanChooser {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            on_pick,
            on_switch,
            on_close,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let travel = spring_of(should_reduce_motion());
        let thumb = use_travel_group(window, cx);
        let picked_id = state.picked_plan_id;
        let current_id = state.plan_id;
        let seats_used = state.used.seats;
        let is_same_plan = picked_id == current_id;
        let switch_state = switch_state_of(state.is_switching_plan);
        let switch_labels = switch_labels_of(plan_of(picked_id));
        let pick = move |value: String| {
            let found = PLANS.iter().find(|candidate| candidate.id.value() == value);
            if let Some(plan) = found {
                on_pick.call(plan.id);
            }
        };
        let close_on_escape = {
            let on_close = on_close.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                if key != "Escape" {
                    return;
                }
                prevent_default();
                on_close.call(());
            }
        };
        html::tag()
            .look(
                Look::new()
                    .bg(theme().card.opacity(0.7))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_lg)
                    .p_2()
                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
            )
            .on_key_down(close_on_escape)
            .child(
                RadioGroupPrimitive::new()
                    .look(Look::new().flex().flex_col().gap_1())
                    .value(picked_id.value())
                    .on_value_change(pick)
                    .aria_label("Plans")
                    .children(PLANS.iter().map(|plan| {
                        PlanRadio::new(*plan, picked_id, current_id, thumb, travel)
                            .key(plan.name)
                            .seats_used(seats_used)
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_end()
                            .gap_2()
                            .px_1()
                            .pb_1(),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_close.call(()))
                            .child("Close"),
                    )
                    .child(
                        MorphButton::new()
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .state(switch_state)
                            .labels(switch_labels)
                            .disabled(is_same_plan)
                            .on_click(move |_| on_switch.call(())),
                    ),
            )
    }
}

struct CancelConfirm {
    key: Key,
    plan_name: &'static str,
    pressed: Option<&'static str>,
    on_keep: EventHandler<()>,
    on_confirm: EventHandler<()>,
}

component!(CancelConfirm);

impl CancelConfirm {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            plan_name: "",
            pressed: None,
            on_keep: Callback::new(|_| {}),
            on_confirm: Callback::new(|_| {}),
        }
    }

    pub fn plan_name(mut self, plan_name: &'static str) -> Self {
        self.plan_name = plan_name;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_keep(mut self, on_keep: impl Fn(()) + 'static) -> Self {
        self.on_keep = Callback::new(on_keep);
        self
    }

    pub fn on_confirm(mut self, on_confirm: impl Fn(()) + 'static) -> Self {
        self.on_confirm = Callback::new(on_confirm);
        self
    }
}

impl RenderOnce for CancelConfirm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            plan_name,
            pressed,
            on_keep,
            on_confirm,
            ..
        } = self;

        let group_label = format!("Cancel the {plan_name} plan");
        let question = format!("Cancel the {plan_name} plan?");
        let stays_line = format!(
            "It stays active until {RENEWAL_DATE}, then the workspace moves to Starter and keeps 5 seats."
        );
        let is_confirm_pressed = pressed == Some("confirm-cancel");
        let confirm_look = pressed_solid_of(is_confirm_pressed);
        let keep_on_escape = {
            let on_keep = on_keep.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                if key != "Escape" {
                    return;
                }
                prevent_default();
                on_keep.call(());
            }
        };
        html::tag()
            .look(
                Look::new()
                    .bg(theme().destructive.opacity(0.06))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_lg)
                    .p_3(),
            )
            .role(Role::Group)
            .aria_label(group_label)
            .on_key_down(keep_on_escape)
            .child(
                html::inline()
                    .look(Look::new().text_size(px(13.0)))
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child(question),
                    )
                    .child(format!(" {stays_line}")),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().justify_end().gap_2())
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .data("keep-plan", true)
                            .on_click(move |_| on_keep.call(()))
                            .child("Keep the plan"),
                    )
                    .child(
                        Button::new()
                            .look(confirm_look)
                            .r#type("button")
                            .variant(ButtonVariant::Destructive)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_confirm.call(()))
                            .child("Cancel subscription"),
                    ),
            )
    }
}

pub struct PlanCard {
    key: Key,
    state: BillingState,
    pressed: Option<&'static str>,
    on_toggle_chooser: EventHandler<()>,
    on_pick: EventHandler<PlanId>,
    on_switch: EventHandler<()>,
    on_ask_cancel: EventHandler<()>,
    on_keep: EventHandler<()>,
    on_confirm_cancel: EventHandler<()>,
    on_resume: EventHandler<()>,
}

component!(PlanCard);

#[allow(dead_code)]
impl PlanCard {
    #[track_caller]
    pub fn new(state: BillingState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            on_toggle_chooser: Callback::new(|_| {}),
            on_pick: Callback::new(|_| {}),
            on_switch: Callback::new(|_| {}),
            on_ask_cancel: Callback::new(|_| {}),
            on_keep: Callback::new(|_| {}),
            on_confirm_cancel: Callback::new(|_| {}),
            on_resume: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_toggle_chooser(mut self, on_toggle_chooser: impl Fn(()) + 'static) -> Self {
        self.on_toggle_chooser = Callback::new(on_toggle_chooser);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(PlanId) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }

    pub fn on_switch(mut self, on_switch: impl Fn(()) + 'static) -> Self {
        self.on_switch = Callback::new(on_switch);
        self
    }

    pub fn on_ask_cancel(mut self, on_ask_cancel: impl Fn(()) + 'static) -> Self {
        self.on_ask_cancel = Callback::new(on_ask_cancel);
        self
    }

    pub fn on_keep(mut self, on_keep: impl Fn(()) + 'static) -> Self {
        self.on_keep = Callback::new(on_keep);
        self
    }

    pub fn on_confirm_cancel(mut self, on_confirm_cancel: impl Fn(()) + 'static) -> Self {
        self.on_confirm_cancel = Callback::new(on_confirm_cancel);
        self
    }

    pub fn on_resume(mut self, on_resume: impl Fn(()) + 'static) -> Self {
        self.on_resume = Callback::new(on_resume);
        self
    }
}

impl RenderOnce for PlanCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            state,
            pressed,
            on_toggle_chooser,
            on_pick,
            on_switch,
            on_ask_cancel,
            on_keep,
            on_confirm_cancel,
            on_resume,
            ..
        } = self;

        let plan = plan_of(state.plan_id);
        let is_cancelling = state.is_cancelling;
        let status = status_of(is_cancelling);
        let plan_title = format!("{} plan", plan.name);
        let price = f64::from(plan.price);
        let renewal_line = renewal_line_of(is_cancelling, plan);
        let is_paid = plan.price > 0;
        let end_label = end_label_of(is_cancelling);
        let end_expanded = end_expanded_of(is_cancelling, state.is_confirming_cancel);
        let end_look = end_look_of(is_cancelling, pressed);
        let own_surface_look = cn([
            surface_look(),
            Look::new()
                .relative()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .at_container(px(576.0), |look| look.p_5()),
        ]);

        let press_end = move |_: ClickEvent| {
            if is_cancelling {
                on_resume.call(());
                return;
            }
            on_ask_cancel.call(());
        };

        div()
            .look(own_surface_look)
            .child(Wash::new())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_start()
                            .gap_x_4()
                            .gap_y_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_basis(rems(14.0))
                                    .flex_col()
                                    .gap_1p5(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(
                                                Swap::new()
                                                    .swap_key(plan.name)
                                                    .content(move || plan_title.clone()),
                                            ),
                                    )
                                    .child(
                                        Badge::new().variant(status.variant).child(
                                            AnimatedSize::new()
                                                .r#as(AnimatedSizeAs::Span)
                                                .axis(SizeAxis::Width)
                                                .content_look(Look::new().flex())
                                                .child(
                                                    Swap::new()
                                                        .swap_key(status.key)
                                                        .content(move || status.label.clone()),
                                                ),
                                        ),
                                    ),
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
                                            .value(price)
                                            .format(WHOLE_DOLLARS),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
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
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        Swap::new()
                                            .swap_key(renewal_line.clone())
                                            .content(move || renewal_line.clone()),
                                    ),
                            ),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .data("change-plan", true)
                            .aria_expanded(state.is_choosing_plan)
                            .on_click({
                                let on_toggle_chooser = on_toggle_chooser.clone();
                                move |_| on_toggle_chooser.call(())
                            })
                            .child("Change plan"),
                    ),
            )
            .child(
                Fold::new().open(state.is_choosing_plan).child(
                    PlanChooser::new(state.clone())
                        .on_pick(move |event| on_pick.call(event))
                        .on_switch(move |event| on_switch.call(event))
                        .on_close(move |event| on_toggle_chooser.call(event)),
                ),
            )
            .when(is_paid, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().gap_3())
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
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child("Prices are illustrative"),
                                )
                                .child(
                                    Button::new()
                                        .look(end_look)
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .data("plan-end", true)
                                        .aria_expanded(end_expanded.as_deref() == Some("true"))
                                        .on_click(press_end)
                                        .child(
                                            AnimatedSize::new()
                                                .r#as(AnimatedSizeAs::Span)
                                                .axis(SizeAxis::Width)
                                                .content_look(Look::new().flex())
                                                .child(
                                                    Swap::new()
                                                        .swap_key(end_label)
                                                        .content(move || end_label),
                                                ),
                                        ),
                                ),
                        )
                        .child(
                            Fold::new().open(state.is_confirming_cancel).child(
                                CancelConfirm::new()
                                    .plan_name(plan.name)
                                    .pressed(pressed)
                                    .on_keep(move |event| on_keep.call(event))
                                    .on_confirm(move |event| on_confirm_cancel.call(event)),
                            ),
                        ),
                )
            })
    }
}

use gpui::{FocusHandle, Role};
use ndekoui_gpui::icons::{PlusIcon, StoreIcon};
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::payment_card::{CARD_NUMBER_FIELD, CVC_FIELD, EXPIRY_DATE_FIELD};
use ndekoui_gpui::payment_inputs::use_payment_inputs;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

use super::parts::card_mark::CardMark;

#[derive(Clone)]
struct BillingPlan {
    value: &'static str,
    label: &'static str,
    price: &'static str,
    badge: Option<&'static str>,
}

const BILLING_PLANS: [BillingPlan; 2] = [
    BillingPlan {
        value: "monthly",
        label: "Monthly",
        price: "$32 per month",
        badge: None,
    },
    BillingPlan {
        value: "yearly",
        label: "Yearly",
        price: "$320 per year",
        badge: Some("2 months free"),
    },
];

fn icon_tile_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_10()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
}

fn plan_tile_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .cursor_pointer()
        .flex_col()
        .gap_1()
        .rounded(theme().radius_lg)
        .bg(theme().card)
        .px_3p5()
        .py_3()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().border)
        .transition(Moves::SHADOW, 150, Curve::Default)
        .has_data("checked", |look| {
            look.shadow_css(&[
                BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0)),
                BoxShadow::new(px(0.0), px(6.0), theme().primary.opacity(0.35))
                    .blur_radius(px(16.0))
                    .spread_radius(px(-8.0)),
            ])
            .ring_color(theme().primary.opacity(0.45))
        })
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

const FIELD_REVEAL_TRANSITION: Transition =
    Transition::tween(0.2, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const FIELD_REVEAL_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target::NONE,
    transition: FIELD_REVEAL_TRANSITION,
    delay: 0.0,
    exit_transition: Transition::Instant,
    exit_delay: 0.0,
};

pub struct Dialog17 {
    key: Key,
}

component!(Dialog17);
ndekoui_gpui::default_new!(Dialog17);

#[allow(dead_code)]
impl Dialog17 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dialog17 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let name_id = format!("{id}-name");
        let coupon_id = format!("{id}-coupon");
        let is_coupon_shown = use_signal(window, cx, || false);
        let coupon_code = use_signal(window, cx, String::new);
        let should_focus_coupon = use_hook(window, cx, || CopyValue::new(false));
        let payment = use_payment_inputs(window, cx);
        let card_number_attributes = payment.card_number_attributes(CARD_NUMBER_FIELD.id);
        let expiry_date_attributes = payment.expiry_date_attributes(EXPIRY_DATE_FIELD.id);
        let cvc_attributes = payment.cvc_attributes(CVC_FIELD.id);
        let coupon = use_presence(window, cx, is_coupon_shown(), FIELD_REVEAL_VARIANTS);
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let show_coupon = {
            let is_coupon_shown = is_coupon_shown.clone();
            let should_focus_coupon = should_focus_coupon.clone();
            move |_| {
                should_focus_coupon.set(true);
                is_coupon_shown.set(true);
            }
        };
        let focus_coupon = move |event: FocusHandle| {
            let should_focus = *should_focus_coupon.peek();
            if !should_focus {
                return;
            }
            should_focus_coupon.set(false);
            let element = event;
            spawn(async move {
                control::focus(&element);
            });
        };
        Dialog::new()
            .child(DialogTrigger::new().look(look).child("Check out"))
            .child(
                DialogContent::new()
                    .look(Look::new().max_w(rems(28.0)))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                div()
                                    .look(icon_tile_look())
                                    .data("aria-hidden", true)
                                    .child(StoreIcon::new().look(Look::new().size_5())),
                            )
                            .child(
                                DialogHeader::new()
                                    .child(DialogTitle::new().child("Confirm and pay"))
                                    .child(
                                        DialogDescription::new()
                                            .child("Pay securely and cancel at any time."),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_5())
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_4())
                                    .child(
                                        RadioGroup::new()
                                            .look(Look::new().grid_cols(2).gap_2())
                                            .default_value("yearly")
                                            .aria_label("Billing period")
                                            .children(
                                                BILLING_PLANS
                                                    .iter()
                                                    .map(|plan| {
                                                        html::label()
                                                            .key(plan.value)
                                                            .look(plan_tile_look())
                                                            .child(
                                                                RadioGroupItem::new()
                                                                    .look(Look::new().sr_only())
                                                                    .value(plan.value),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new().flex().items_start().justify_between().gap_2(),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_color(theme().foreground)
                                                                                    .text_size(px(13.0))
                                                                                    .font_weight(FontWeight::MEDIUM),
                                                                            )
                                                                            .child(plan.label),
                                                                    )
                                                                    .when_some(
                                                                        plan.badge,
                                                                        |parent, badge| {
                                                                            parent
                                                                                .child(
                                                                                    Badge::new().variant(BadgeVariant::Success).child(badge),
                                                                                )
                                                                        },
                                                                    ),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_color(theme().muted_foreground)
                                                                            .text_size(px(13.0))
                                                                            .tabular(),
                                                                    )
                                                                    .child(plan.price),
                                                            )
                                                    }),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().grid().gap_2())
                                            .child(
                                                Label::new().r#for(name_id.clone()).child("Name on card"),
                                            )
                                            .child(
                                                Input::new()
                                                    .id(name_id)
                                                    .placeholder("Amara Okafor")
                                                    .required(true),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().grid().gap_2())
                                            .role(Role::Group)
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().foreground)
                                                            .text_size(px(13.0))
                                                            .line_height(relative(1.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child("Card details"),
                                            )
                                            .child(
                                                div()
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new().relative().focus_within(|look| look.z(10)),
                                                            )
                                                            .child(
                                                                Input::new()
                                                                    .look(
                                                                        Look::new()
                                                                            .peer("peer")
                                                                            .rounded_b_none()
                                                                            .pr_9()
                                                                            .shadow_none(),
                                                                    )
                                                                    .id(CARD_NUMBER_FIELD.id)
                                                                    .when_some(
                                                                        payment.card_number(),
                                                                        |parent, value| parent.value(value),
                                                                    )
                                                                    .on_input({
                                                                        let payment = payment.clone();
                                                                        move |event| payment.change_card_number(event)
                                                                    })
                                                                    .on_mounted({
                                                                        let payment = payment.clone();
                                                                        move |_| payment.mount_card_number()
                                                                    })
                                                                    .placeholder(payment.card_number_placeholder())
                                                                    .attributes(card_number_attributes),
                                                            )
                                                            .child(
                                                                CardMark::new()
                                                                    .when_some(
                                                                        payment.card_type(),
                                                                        |parent, card_type| parent.card_type(card_type),
                                                                    ),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().mt_neg_px().flex())
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .min_w_0()
                                                                            .flex_1()
                                                                            .focus_within(|look| look.z(10)),
                                                                    )
                                                                    .child(
                                                                        Input::new()
                                                                            .look(
                                                                                Look::new().rounded_r_none().rounded_t_none().shadow_none(),
                                                                            )
                                                                            .id(EXPIRY_DATE_FIELD.id)
                                                                            .when_some(
                                                                                payment.expiry_date(),
                                                                                |parent, value| parent.value(value),
                                                                            )
                                                                            .on_input({
                                                                                let payment = payment.clone();
                                                                                move |event| payment.change_expiry_date(event)
                                                                            })
                                                                            .on_key_down({
                                                                                let payment = payment.clone();
                                                                                move |event| payment.leave_expiry_date(event)
                                                                            })
                                                                            .on_mounted({
                                                                                let payment = payment.clone();
                                                                                move |_| payment.mount_expiry_date()
                                                                            })
                                                                            .placeholder(payment.expiry_date_placeholder())
                                                                            .attributes(expiry_date_attributes),
                                                                    ),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .ml_neg_px()
                                                                            .min_w_0()
                                                                            .flex_1()
                                                                            .focus_within(|look| look.z(10)),
                                                                    )
                                                                    .child(
                                                                        Input::new()
                                                                            .look(
                                                                                Look::new().rounded_l_none().rounded_t_none().shadow_none(),
                                                                            )
                                                                            .id(CVC_FIELD.id)
                                                                            .when_some(
                                                                                payment.cvc(),
                                                                                |parent, value| parent.value(value),
                                                                            )
                                                                            .on_input({
                                                                                let payment = payment.clone();
                                                                                move |event| payment.change_cvc(event)
                                                                            })
                                                                            .on_key_down({
                                                                                let payment = payment.clone();
                                                                                move |event| payment.leave_cvc(event)
                                                                            })
                                                                            .on_mounted(move |_| payment.mount_cvc())
                                                                            .placeholder(payment.cvc_placeholder())
                                                                            .attributes(cvc_attributes),
                                                                    ),
                                                            ),
                                                    ),
                                            ),
                                    )
                                    .when(
                                        !is_coupon_shown(),
                                        |parent| {
                                            parent
                                                .child(
                                                    Button::new()
                                                        .look(Look::new().ml_neg_2p5().w_fit())
                                                        .r#type("button")
                                                        .variant(ButtonVariant::Ghost)
                                                        .size(ButtonSize::Sm)
                                                        .on_click(show_coupon)
                                                        .child(PlusIcon::new().look(Look::new().opacity(0.6)))
                                                        .child("Add coupon"),
                                                )
                                        },
                                    )
                                    .when(
                                        coupon.is_mounted(),
                                        |parent| {
                                            parent
                                                .child(
                                                    div()
                                                        .look(coupon.look())
                                                        .child(
                                                            div()
                                                                .look(Look::new().grid().gap_2())
                                                                .child(
                                                                    Label::new().r#for(coupon_id.clone()).child("Coupon code"),
                                                                )
                                                                .child(
                                                                    Input::new()
                                                                        .id(coupon_id)
                                                                        .placeholder("SPRING-25")
                                                                        .value(coupon_code())
                                                                        .on_value_change(move |code: String| coupon_code.set(code))
                                                                        .on_mounted(focus_coupon),
                                                                ),
                                                        )
                                                        .carried(coupon),
                                                )
                                        },
                                    ),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().w_full())
                                    .r#type("button")
                                    .size(ButtonSize::Lg)
                                    .child("Subscribe"),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_center()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                "Payments are non-refundable. You can cancel at any time.",
                            ),
                    ),
            )
    }
}

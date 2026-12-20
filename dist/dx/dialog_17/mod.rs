use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{PlusIcon, StoreIcon};
use ndekoui_dioxus::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::payment_card::{CARD_NUMBER_FIELD, CVC_FIELD, EXPIRY_DATE_FIELD};
use ndekoui_dioxus::payment_inputs::use_payment_inputs;
use ndekoui_dioxus::use_id;

use self::parts::card_mark::CardMark;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::input::Input;
use crate::components::label::Label;
use crate::components::radio_group::{RadioGroup, RadioGroupItem};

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

const ICON_TILE: &str =
    "keycap-3d text-muted-foreground flex size-10 shrink-0 items-center justify-center rounded-lg";

const PLAN_TILE: &str = concat!(
    "relative flex cursor-pointer flex-col gap-1 rounded-lg bg-card px-3.5 py-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border transition-[box-shadow] duration-150 ",
    "has-data-checked:shadow-[0_1px_2px_rgb(0_0_0/0.04),0_6px_16px_-8px_color-mix(in_oklab,var(--primary)_35%,transparent)] has-data-checked:ring-primary/45 ",
    "has-focus-visible:ring-[3px] has-focus-visible:ring-ring/25",
);

const FIELD_REVEAL_TRANSITION: Transition =
    Transition::tween(0.2, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

/// The coupon field fades in, and never leaves.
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

/// A billing period, card fields and a coupon field on demand.
#[component]
pub fn Dialog17() -> Element {
    let id = use_id();
    let name_id = format!("{id}-name");
    let card_label_id = format!("{id}-card");
    let coupon_id = format!("{id}-coupon");
    let mut is_coupon_shown = use_signal(|| false);
    let mut coupon_code = use_signal(String::new);
    let mut should_focus_coupon = use_hook(|| CopyValue::new(false));
    let payment = use_payment_inputs();
    let card_number_attributes = payment.card_number_attributes(CARD_NUMBER_FIELD.id);
    let expiry_date_attributes = payment.expiry_date_attributes(EXPIRY_DATE_FIELD.id);
    let cvc_attributes = payment.cvc_attributes(CVC_FIELD.id);
    let coupon = use_presence(is_coupon_shown(), FIELD_REVEAL_VARIANTS);
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let show_coupon = move |_| {
        should_focus_coupon.set(true);
        is_coupon_shown.set(true);
    };
    // The coupon field takes the focus as "Add coupon" shows it, not as
    // the dialog opens again on it.
    let focus_coupon = move |event: MountedEvent| {
        let should_focus = *should_focus_coupon.peek();
        if !should_focus {
            return;
        }
        should_focus_coupon.set(false);
        let element = event.data();
        spawn(async move {
            let _ = element.set_focus(true).await;
        });
    };
    rsx! {
        Dialog {
            DialogTrigger { class, "Check out" }
            DialogContent { class: "max-w-md",
                div { class: "flex flex-col gap-4",
                    span { "aria-hidden": "true", class: ICON_TILE,
                        StoreIcon { class: "size-5" }
                    }
                    DialogHeader {
                        DialogTitle { "Confirm and pay" }
                        DialogDescription { "Pay securely and cancel at any time." }
                    }
                }
                form { class: "flex flex-col gap-5",
                    div { class: "flex flex-col gap-4",
                        RadioGroup {
                            default_value: "yearly",
                            aria_label: "Billing period",
                            class: "grid-cols-2 gap-2",
                            for plan in BILLING_PLANS.iter() {
                                label { key: "{plan.value}", class: PLAN_TILE,
                                    RadioGroupItem {
                                        value: "{plan.value}",
                                        class: "sr-only",
                                    }
                                    span { class: "flex items-start justify-between gap-2",
                                        span { class: "text-foreground text-[13px] font-medium",
                                            "{plan.label}"
                                        }
                                        if let Some(badge) = plan.badge {
                                            Badge { variant: BadgeVariant::Success, "{badge}" }
                                        }
                                    }
                                    span { class: "text-muted-foreground text-[13px] tabular-nums",
                                        "{plan.price}"
                                    }
                                }
                            }
                        }
                        div { class: "grid gap-2",
                            Label { r#for: "{name_id}", "Name on card" }
                            Input {
                                id: "{name_id}",
                                autocomplete: "cc-name",
                                placeholder: "Amara Okafor",
                                required: true,
                            }
                        }
                        div {
                            role: "group",
                            "aria-labelledby": "{card_label_id}",
                            class: "grid gap-2",
                            span {
                                id: "{card_label_id}",
                                class: "text-foreground text-[13px] leading-none font-medium",
                                "Card details"
                            }
                            div {
                                div { class: "relative focus-within:z-10",
                                    Input {
                                        id: CARD_NUMBER_FIELD.id,
                                        class: "peer rounded-b-none pe-9 shadow-none [direction:inherit]",
                                        value: payment.card_number(),
                                        oninput: move |event| payment.change_card_number(event),
                                        onmounted: move |_| payment.mount_card_number(),
                                        attributes: card_number_attributes,
                                    }
                                    CardMark { card_type: payment.card_type() }
                                }
                                div { class: "-mt-px flex",
                                    div { class: "min-w-0 flex-1 focus-within:z-10",
                                        Input {
                                            id: EXPIRY_DATE_FIELD.id,
                                            class: "rounded-e-none rounded-t-none shadow-none [direction:inherit]",
                                            value: payment.expiry_date(),
                                            oninput: move |event| payment.change_expiry_date(event),
                                            onkeydown: move |event| payment.leave_expiry_date(event),
                                            onmounted: move |_| payment.mount_expiry_date(),
                                            attributes: expiry_date_attributes,
                                        }
                                    }
                                    div { class: "-ms-px min-w-0 flex-1 focus-within:z-10",
                                        Input {
                                            id: CVC_FIELD.id,
                                            class: "rounded-s-none rounded-t-none shadow-none [direction:inherit]",
                                            value: payment.cvc(),
                                            oninput: move |event| payment.change_cvc(event),
                                            onkeydown: move |event| payment.leave_cvc(event),
                                            onmounted: move |_| payment.mount_cvc(),
                                            attributes: cvc_attributes,
                                        }
                                    }
                                }
                            }
                        }
                        if !is_coupon_shown() {
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                class: "-ms-2.5 w-fit",
                                onclick: show_coupon,
                                PlusIcon { class: "opacity-60" }
                                "Add coupon"
                            }
                        }
                        if coupon.is_mounted() {
                            div {
                                style: coupon.style(),
                                "data-ndekoui-presence": coupon.mark(),
                                onmounted: move |event| coupon.on_mounted(event),
                                div { class: "grid gap-2",
                                    Label { r#for: "{coupon_id}", "Coupon code" }
                                    Input {
                                        id: "{coupon_id}",
                                        placeholder: "SPRING-25",
                                        value: "{coupon_code()}",
                                        on_value_change: move |code: String| coupon_code.set(code),
                                        onmounted: focus_coupon,
                                    }
                                }
                            }
                        }
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Lg,
                        class: "w-full",
                        "Subscribe"
                    }
                }
                p { class: "text-muted-foreground text-center text-xs",
                    "Payments are non-refundable. You can cancel at any time."
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

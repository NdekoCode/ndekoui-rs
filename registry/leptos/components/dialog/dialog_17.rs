use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{PlusIcon, StoreIcon};
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::payment_card::{CARD_NUMBER_FIELD, CVC_FIELD, EXPIRY_DATE_FIELD};
use ndekoui_leptos::payment_inputs::use_payment_inputs;
use ndekoui_leptos::use_id;

use super::parts::card_mark::CardMark;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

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

fn plan_of(plan: &'static BillingPlan) -> impl IntoView + use<> {
    let badge = plan
        .badge
        .map(|badge| view! { <Badge variant=BadgeVariant::Success>{badge}</Badge> });
    view! {
        <label class=PLAN_TILE>
            <RadioGroupItem value=plan.value class="sr-only" />
            <span class="flex items-start justify-between gap-2">
                <span class="text-foreground text-[13px] font-medium">{plan.label}</span>
                {badge}
            </span>
            <span class="text-muted-foreground text-[13px] tabular-nums">{plan.price}</span>
        </label>
    }
}

/// A billing period, card fields and a coupon field on demand.
#[component]
pub fn Dialog17() -> impl IntoView {
    let id = use_id();
    let name_id = format!("{id}-name");
    let card_label_id = format!("{id}-card");
    let coupon_id = StoredValue::new(format!("{id}-coupon"));
    let is_coupon_shown = RwSignal::new(false);
    let coupon_code = RwSignal::new(String::new());
    let coupon_ref = NodeRef::<leptos::html::Input>::new();
    let should_focus_coupon = StoredValue::new(false);
    let payment = use_payment_inputs();
    let card_type = Signal::derive(move || payment.card_type());
    let coupon = use_presence(is_coupon_shown, FIELD_REVEAL_VARIANTS);
    let coupon_value = Signal::derive(move || coupon_code.get());
    let plans = move || {
        let plans = BILLING_PLANS.iter().map(plan_of);
        plans.collect_view()
    };
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let show_coupon = move |_| {
        should_focus_coupon.set_value(true);
        is_coupon_shown.set(true);
    };
    let change_coupon_code = move |code: String| coupon_code.set(code);
    // Effects run after mount, and never on the server. The coupon field
    // takes the focus as "Add coupon" shows it, not as the dialog opens
    // again on it.
    Effect::new(move |_| {
        let Some(input) = coupon_ref.get() else {
            return;
        };
        let should_focus = should_focus_coupon.get_value();
        if !should_focus {
            return;
        }
        should_focus_coupon.set_value(false);
        let _ = input.focus();
    });
    view! {
        <Dialog>
            <DialogTrigger class=class>"Check out"</DialogTrigger>
            <DialogContent class="max-w-md">
                <div class="flex flex-col gap-4">
                    <span aria-hidden="true" class=ICON_TILE>
                        <StoreIcon class="size-5" />
                    </span>
                    <DialogHeader>
                        <DialogTitle>"Confirm and pay"</DialogTitle>
                        <DialogDescription>"Pay securely and cancel at any time."</DialogDescription>
                    </DialogHeader>
                </div>
                <form class="flex flex-col gap-5">
                    <div class="flex flex-col gap-4">
                        <RadioGroup
                            default_value="yearly"
                            attr:aria-label="Billing period"
                            class="grid-cols-2 gap-2"
                        >
                            {plans}
                        </RadioGroup>
                        <div class="grid gap-2">
                            <Label attr:r#for=name_id.clone()>"Name on card"</Label>
                            <Input
                                id=name_id.clone()
                                attr:autocomplete="cc-name"
                                attr:placeholder="Amara Okafor"
                                attr:required=true
                            />
                        </div>
                        <div role="group" aria-labelledby=card_label_id.clone() class="grid gap-2">
                            <span
                                id=card_label_id.clone()
                                class="text-foreground text-[13px] leading-none font-medium"
                            >
                                "Card details"
                            </span>
                            <div>
                                <div class="relative focus-within:z-10">
                                    <Input
                                        {..payment.card_number_props()}
                                        id=CARD_NUMBER_FIELD.id
                                        class="peer rounded-b-none pe-9 shadow-none [direction:inherit]"
                                    />
                                    <CardMark card_type=card_type />
                                </div>
                                <div class="-mt-px flex">
                                    <div class="min-w-0 flex-1 focus-within:z-10">
                                        <Input
                                            {..payment.expiry_date_props()}
                                            id=EXPIRY_DATE_FIELD.id
                                            class="rounded-e-none rounded-t-none shadow-none [direction:inherit]"
                                        />
                                    </div>
                                    <div class="-ms-px min-w-0 flex-1 focus-within:z-10">
                                        <Input
                                            {..payment.cvc_props()}
                                            id=CVC_FIELD.id
                                            class="rounded-s-none rounded-t-none shadow-none [direction:inherit]"
                                        />
                                    </div>
                                </div>
                            </div>
                        </div>
                        <Show when=move || !is_coupon_shown.get()>
                            <Button
                                r#type="button"
                                variant=ButtonVariant::Ghost
                                size=ButtonSize::Sm
                                class="-ms-2.5 w-fit"
                                on_click=show_coupon
                            >
                                <PlusIcon class="opacity-60" />
                                "Add coupon"
                            </Button>
                        </Show>
                        <Show when=move || coupon.is_mounted()>
                            <div style=move || coupon.style() node_ref=coupon.node()>
                                <div class="grid gap-2">
                                    <Label attr:r#for=coupon_id.get_value()>"Coupon code"</Label>
                                    <Input
                                        node_ref=coupon_ref
                                        id=coupon_id.get_value()
                                        attr:placeholder="SPRING-25"
                                        value=coupon_value
                                        on_value_change=change_coupon_code
                                    />
                                </div>
                            </div>
                        </Show>
                    </div>
                    <Button r#type="button" size=ButtonSize::Lg class="w-full">"Subscribe"</Button>
                </form>
                <p class="text-muted-foreground text-center text-xs">
                    "Payments are non-refundable. You can cancel at any time."
                </p>
            </DialogContent>
        </Dialog>
    }
}

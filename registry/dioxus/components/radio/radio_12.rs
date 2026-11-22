use dioxus::prelude::*;
use ndekoui_dioxus::icons::{AppleBrandIcon, CreditCardIcon, Icon, IconProps, PaypalBrandIcon};
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

struct PaymentMethod {
    value: &'static str,
    label: &'static str,
    icon: Icon,
}

const PAYMENT_METHODS: &[PaymentMethod] = &[
    PaymentMethod {
        value: "card",
        label: "Card",
        icon: CreditCardIcon,
    },
    PaymentMethod {
        value: "paypal",
        label: "PayPal",
        icon: PaypalBrandIcon,
    },
    PaymentMethod {
        value: "apple-pay",
        label: "Apple Pay",
        icon: AppleBrandIcon,
    },
];

const METHOD_TILE: &str = concat!(
    "relative flex cursor-pointer flex-col items-center gap-3 rounded-lg bg-card px-2 py-3 text-center shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border transition-[box-shadow] duration-150 ",
    "has-data-checked:shadow-[0_1px_2px_rgb(0_0_0/0.04),0_6px_16px_-8px_color-mix(in_oklab,var(--primary)_35%,transparent)] has-data-checked:ring-primary/45 ",
    "has-focus-visible:ring-[3px] has-focus-visible:ring-ring/25",
);

/// Three centred tiles with an icon and a name for the payment method.
#[component]
pub fn Radio12() -> Element {
    let id = use_id();
    rsx! {
        RadioGroup {
            default_value: "card",
            aria_label: "Payment method",
            class: "grid-cols-3 gap-2",
            {
                PAYMENT_METHODS
                    .iter()
                    .map(|method| {
                        let item_id = format!("{id}-{}", method.value);
                        rsx! {
                            div { key: "{method.value}", class: METHOD_TILE,
                                RadioGroupItem { value: "{method.value}", id: "{item_id}", class: "sr-only" }
                                {
                                    (method
                                        .icon)(IconProps {
                                        class: Some("text-muted-foreground size-5".to_string()),
                                        ..Default::default()
                                    })
                                }
                                Label {
                                    r#for: "{item_id}",
                                    class: "cursor-pointer text-xs after:absolute after:inset-0",
                                    "{method.label}"
                                }
                            }
                        }
                    })
            }
        }
    }
}

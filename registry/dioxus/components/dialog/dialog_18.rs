use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, RefreshCcwIcon};
use ndekoui_dioxus::use_id;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
    DialogTrigger,
};
use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

struct Plan {
    value: &'static str,
    label: &'static str,
    price: &'static str,
}

const PLANS: [Plan; 3] = [
    Plan {
        value: "essential",
        label: "Essential",
        price: "$4 per member, monthly",
    },
    Plan {
        value: "standard",
        label: "Standard",
        price: "$19 per member, monthly",
    },
    Plan {
        value: "enterprise",
        label: "Enterprise",
        price: "$32 per member, monthly",
    },
];

const FEATURES: [&str; 6] = [
    "Unlimited projects",
    "Exports without a watermark",
    "Unlimited members and free viewers",
    "Unlimited file uploads",
    "Refund within 7 days",
    "Advanced permissions",
];

const ICON_TILE: &str =
    "keycap-3d text-muted-foreground flex size-10 shrink-0 items-center justify-center rounded-lg";

const PLAN_CARD: &str = concat!(
    "relative flex w-full items-center gap-3 rounded-lg bg-card px-3.5 py-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border transition-[box-shadow] duration-150 ",
    "has-data-checked:shadow-[0_1px_2px_rgb(0_0_0/0.04),0_6px_16px_-8px_color-mix(in_oklab,var(--primary)_35%,transparent)] has-data-checked:ring-primary/45",
);

/// Plans as choice cards, with what every paid plan includes.
#[component]
pub fn Dialog18() -> Element {
    let id = use_id();
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let class_2 = cn(&[&button_variants(ButtonVariant::Outline, ButtonSize::Lg)]);
    let class_3 = cn(&[&button_variants(ButtonVariant::Default, ButtonSize::Lg)]);
    rsx! {
        Dialog {
            DialogTrigger { class, "Change plan" }
            DialogContent { class: "max-w-md",
                div { class: "flex flex-col gap-4",
                    span { aria_hidden: "true", class: ICON_TILE,
                        RefreshCcwIcon { class: "size-5" }
                    }
                    DialogHeader {
                        DialogTitle { "Change your plan" }
                        DialogDescription { "The new price applies from your next invoice." }
                    }
                }
                form { class: "flex flex-col gap-5",
                    RadioGroup {
                        default_value: "standard",
                        aria_label: "Plan",
                        class: "gap-2",
                        {
                            PLANS
                                .iter()
                                .map(|plan| {
                                    let item_id = format!("{id}-{}", plan.value);
                                    let description_id = format!("{item_id}-description");
                                    rsx! {
                                        div { key: "{plan.value}", class: PLAN_CARD,
                                            RadioGroupItem {
                                                value: "{plan.value}",
                                                id: "{item_id}",
                                                aria_describedby: "{description_id}",
                                                class: "order-1 after:absolute after:inset-0",
                                            }
                                            div { class: "grid grow gap-1.5",
                                                Label { r#for: "{item_id}", "{plan.label}" }
                                                p {
                                                    id: "{description_id}",
                                                    class: "text-muted-foreground text-xs tabular-nums",
                                                    "{plan.price}"
                                                }
                                            }
                                        }
                                    }
                                })
                        }
                    }
                    div { class: "flex flex-col gap-3",
                        p { class: "text-foreground text-[13px] font-medium",
                            "Every paid plan includes:"
                        }
                        ul { class: "text-muted-foreground flex flex-col gap-2 text-[13px]",
                            for feature in FEATURES.into_iter() {
                                li { key: "{feature}", class: "flex gap-2",
                                    CheckIcon { class: "text-primary-ink mt-0.5 size-4 shrink-0" }
                                    "{feature}"
                                }
                            }
                        }
                    }
                    DialogFooter {
                        DialogClose { class: class_2, "Cancel" }
                        DialogClose { class: class_3, "Change plan" }
                    }
                }
            }
        }
    }
}

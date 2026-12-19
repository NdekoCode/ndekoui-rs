use dioxus::prelude::*;
use ndekoui_dioxus::icons::CreditCardIcon;
use ndekoui_dioxus::input::Input as InputPrimitive;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::payment_card::{
    CARD_IMAGE_HEIGHT, CARD_IMAGE_IMAGES, CARD_IMAGE_VIEW_BOX, CardType,
};
use ndekoui_dioxus::payment_inputs::use_payment_inputs;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::label::LABEL_RECIPE;

const CARD_GROUP_LAYOUT: &str = "flex flex-col overflow-hidden";

const CARD_GROUP_FOCUS: &str = "focus-within:border-foreground/30 focus-within:ring-ring/25 dark:focus-within:border-foreground/25 focus-within:ring-[3px]";

const BARE_INPUT: &str = "placeholder:text-muted-foreground/75 h-8 w-full min-w-0 bg-transparent px-2.5 tabular-nums outline-none [direction:inherit]";

const HAIRLINE: &str = "bg-foreground/12 dark:bg-foreground/15 shrink-0";

const CARD_MARK: &str = "text-muted-foreground pointer-events-none absolute inset-y-0 end-0 flex w-8 items-center justify-center";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

/// The key of the mark's swap: one per card type, as React keys it on the
/// type.
fn card_key_of(card_type: Option<CardType>) -> &'static str {
    let Some(card) = card_type else {
        return "unknown";
    };
    card.display_name()
}

/// Card number, expiry date and security code in one outline, the card's
/// image swapping in once its type is known.
#[component]
pub fn Input51() -> Element {
    let id = use_id();
    let number_id = format!("{id}-number");
    let expiry_id = format!("{id}-expiry");
    let cvc_id = format!("{id}-cvc");
    let payment = use_payment_inputs();
    let should_reduce_motion = use_prefers_reduced_motion();
    let swap_variants = swap_variants_of(should_reduce_motion());
    let card_type = payment.card_type();
    let swap = use_swap(&card_type, |card: &Option<CardType>| card_key_of(*card));
    let swap_rows = swap.rows();
    let number_attributes = payment.card_number_attributes(&number_id);
    let expiry_attributes = payment.expiry_date_attributes(&expiry_id);
    let cvc_attributes = payment.cvc_attributes(&cvc_id);
    let legend_class = cn(&[LABEL_RECIPE, "mb-1.5"]);
    let group_class = cn(&[CONTROL_RECIPE, CARD_GROUP_LAYOUT, CARD_GROUP_FOCUS]);
    let number_class = cn(&[BARE_INPUT, "pe-8"]);
    let row_rule_class = cn(&[HAIRLINE, "h-(--hairline)"]);
    let column_rule_class = cn(&[HAIRLINE, "w-(--hairline)"]);
    rsx! {
        fieldset { class: "w-full max-w-xs",
            legend { class: legend_class, "Card details" }
            div { class: group_class,
                div { class: "relative",
                    InputPrimitive {
                        id: "{number_id}",
                        class: number_class,
                        value: payment.card_number(),
                        oninput: move |event| payment.change_card_number(event),
                        attributes: number_attributes,
                    }
                    span { class: CARD_MARK,
                        for row in swap_rows {
                            SwapRow {
                                key: "{row.key}",
                                card: row.item,
                                presence: row.presence,
                                motion: swap_variants,
                            }
                        }
                    }
                }
                span { class: row_rule_class, aria_hidden: "true" }
                div { class: "flex",
                    InputPrimitive {
                        id: "{expiry_id}",
                        class: BARE_INPUT,
                        value: payment.expiry_date(),
                        oninput: move |event| payment.change_expiry_date(event),
                        onkeydown: move |event| payment.leave_expiry_date(event),
                        attributes: expiry_attributes,
                    }
                    span { class: column_rule_class, aria_hidden: "true" }
                    InputPrimitive {
                        id: "{cvc_id}",
                        class: BARE_INPUT,
                        value: payment.cvc(),
                        oninput: move |event| payment.change_cvc(event),
                        onkeydown: move |event| payment.leave_cvc(event),
                        attributes: cvc_attributes,
                    }
                }
            }
        }
    }
}

/// One card mark of the swap, entering and leaving its place.
#[component]
fn SwapRow(card: Option<CardType>, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            if let Some(card) = card {
                svg {
                    class: "overflow-hidden rounded-[3px]",
                    "aria-label": card.display_name(),
                    "width": "20",
                    "height": CARD_IMAGE_HEIGHT,
                    "viewBox": CARD_IMAGE_VIEW_BOX,
                    "images": CARD_IMAGE_IMAGES,
                    dangerous_inner_html: card.image(),
                }
            }
            if card.is_none() {
                CreditCardIcon { class: "size-4" }
            }
        }
    }
}

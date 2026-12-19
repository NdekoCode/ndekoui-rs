use leptos::prelude::*;
use ndekoui_leptos::icons::CreditCardIcon;
use ndekoui_leptos::input::Input as InputPrimitive;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::payment_card::{
    CARD_IMAGE_HEIGHT, CARD_IMAGE_IMAGES, CARD_IMAGE_VIEW_BOX, CardType,
};
use ndekoui_leptos::payment_inputs::use_payment_inputs;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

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

/// The card's image, as `getCardImageProps` draws it, else a card icon.
fn card_image_of(card_type: Option<CardType>) -> AnyView {
    let Some(card) = card_type else {
        return view! { <CreditCardIcon class="size-4" /> }.into_any();
    };
    view! {
        <svg
            class="overflow-hidden rounded-[3px]"
            aria-label=card.display_name()
            width="20"
            height=CARD_IMAGE_HEIGHT
            viewBox=CARD_IMAGE_VIEW_BOX
            images=CARD_IMAGE_IMAGES
            inner_html=card.image()
        />
    }
    .into_any()
}

/// Card number, expiry date and security code in one outline, the card's
/// image swapping in once its type is known.
#[component]
pub fn Input51() -> impl IntoView {
    let id = use_id();
    let number_id = format!("{id}-number");
    let expiry_id = format!("{id}-expiry");
    let cvc_id = format!("{id}-cvc");
    let payment = use_payment_inputs();
    let should_reduce_motion = use_prefers_reduced_motion();
    let swap_motion = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let card_type = Signal::derive(move || payment.card_type());
    let swap = use_swap(card_type, |card: &Option<CardType>| card_key_of(*card));
    let legend_class = cn(&[LABEL_RECIPE, "mb-1.5"]);
    let group_class = cn(&[CONTROL_RECIPE, CARD_GROUP_LAYOUT, CARD_GROUP_FOCUS]);
    let number_class = cn(&[BARE_INPUT, "pe-8"]);
    let row_rule_class = cn(&[HAIRLINE, "h-(--hairline)"]);
    let column_rule_class = cn(&[HAIRLINE, "w-(--hairline)"]);
    view! {
        <fieldset class="w-full max-w-xs">
            <legend class=legend_class>"Card details"</legend>
            <div class=group_class>
                <div class="relative">
                    <InputPrimitive
                        {..payment.card_number_props()}
                        id=number_id
                        class=number_class
                    />
                    <span class=CARD_MARK>
                        <For each=move || swap.rows() key=|row| row.key let:row>
                            <SwapRow card=row.item presence=row.presence motion=swap_motion />
                        </For>
                    </span>
                </div>
                <span class=row_rule_class aria-hidden="true" />
                <div class="flex">
                    <InputPrimitive
                        {..payment.expiry_date_props()}
                        id=expiry_id
                        class=BARE_INPUT
                    />
                    <span class=column_rule_class aria-hidden="true" />
                    <InputPrimitive {..payment.cvc_props()} id=cvc_id class=BARE_INPUT />
                </div>
            </div>
        </fieldset>
    }
}

/// One card mark of the swap, entering and leaving its place.
#[component]
fn SwapRow(
    card: Option<CardType>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {card_image_of(card)}
        </span>
    }
}

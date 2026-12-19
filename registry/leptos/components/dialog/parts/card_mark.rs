//! The mark at the end of a card number field: the card's image once its
//! type is known, as react-payment-inputs' `getCardImageProps` draws it,
//! else a card icon.

use leptos::prelude::*;
use ndekoui_leptos::icons::CreditCardIcon;
use ndekoui_leptos::payment_card::{
    CARD_IMAGE_HEIGHT, CARD_IMAGE_IMAGES, CARD_IMAGE_VIEW_BOX, CardType,
};

const CARD_MARK: &str = "text-muted-foreground/80 pointer-events-none absolute inset-y-0 end-0 flex items-center pe-2.5 peer-disabled:opacity-50";

fn card_image_of(card_type: Option<CardType>) -> AnyView {
    let Some(card) = card_type else {
        return view! { <CreditCardIcon class="size-4" /> }.into_any();
    };
    view! {
        <svg
            class="overflow-hidden rounded-sm"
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

/// The card's image at the end of the number field, else a card icon.
#[component]
pub fn CardMark(card_type: Signal<Option<CardType>>) -> impl IntoView {
    view! { <span class=CARD_MARK>{move || card_image_of(card_type.get())}</span> }
}

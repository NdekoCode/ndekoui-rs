use dioxus::prelude::*;
use ndekoui_dioxus::icons::CreditCardIcon;
use ndekoui_dioxus::payment_card::{
    CARD_IMAGE_HEIGHT, CARD_IMAGE_IMAGES, CARD_IMAGE_VIEW_BOX, CardType,
};

const CARD_MARK: &str = "text-muted-foreground/80 pointer-events-none absolute inset-y-0 end-0 flex items-center pe-2.5 peer-disabled:opacity-50";

#[component]
pub fn CardMark(card_type: Option<CardType>) -> Element {
    rsx! {
        span { class: CARD_MARK,
            if let Some(card) = card_type {
                svg {
                    class: "overflow-hidden rounded-sm",
                    "aria-label": card.display_name(),
                    "width": "20",
                    "height": CARD_IMAGE_HEIGHT,
                    "viewBox": CARD_IMAGE_VIEW_BOX,
                    "images": CARD_IMAGE_IMAGES,
                    dangerous_inner_html: card.image(),
                }
            }
            if card_type.is_none() {
                CreditCardIcon { class: "size-4" }
            }
        }
    }
}

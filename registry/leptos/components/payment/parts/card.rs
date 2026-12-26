#![allow(dead_code, reason = "each screen uses only some of the parts")]

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::CreditCardIcon;
use ndekoui_leptos::payment_card::{
    CARD_IMAGE_VIEW_BOX, CardType, card_type_of, format_card_number, format_expiry,
    without_whitespace,
};

pub const EXAMPLE_CARD: &str = "4242 4242 4242 4242";

const LONGEST_NUMBER: usize = 23;

const MARK: &str = "h-4 w-6 shrink-0 overflow-hidden rounded-[3px]";

pub fn card_of(number: &str) -> Option<CardType> {
    let digits = without_whitespace(number);
    if digits.is_empty() {
        return None;
    }
    card_type_of(&digits)
}

pub fn number_after(typed: &str) -> String {
    let digits: String = typed
        .chars()
        .filter(|character| character.is_ascii_digit())
        .collect();
    let formatted = format_card_number(&digits);
    formatted.chars().take(LONGEST_NUMBER).collect()
}

pub fn expiry_after(typed: &str, previous: &str) -> String {
    let is_typing = typed.len() > previous.len();
    format_expiry(typed, is_typing)
}

pub fn code_length_of(number: &str) -> usize {
    let card = card_of(number);
    card.map_or(3, CardType::code_length)
}

pub fn code_after(typed: &str, number: &str) -> String {
    let longest = code_length_of(number);
    typed
        .chars()
        .filter(|character| character.is_ascii_digit())
        .take(longest)
        .collect()
}

pub fn code_error_of(code: &str, number: &str) -> Option<String> {
    let wanted = code_length_of(number);
    let is_right = code.chars().count() == wanted;
    if is_right {
        return None;
    }
    Some(format!("The code has {wanted} digits"))
}

#[component]
pub fn CardMark(card: CardType, #[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[MARK, &caller_classes])
    };
    view! {
        <svg
            role="img"
            aria-label=card.display_name()
            viewBox=CARD_IMAGE_VIEW_BOX
            class=classes
            inner_html=card.image()
        ></svg>
    }
}

#[component]
pub fn CardGlyph(#[prop(into)] card: Signal<Option<CardType>>) -> impl IntoView {
    move || {
        let Some(card) = card.get() else {
            return view! { <CreditCardIcon class="text-muted-foreground size-4" /> }.into_any();
        };
        view! { <CardMark card=card /> }.into_any()
    }
}

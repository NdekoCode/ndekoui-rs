use gpui::Role;
use ndekoui_gpui::icons::CreditCardIcon;
use ndekoui_gpui::paint;
use ndekoui_gpui::payment_card::{
    CARD_IMAGE_VIEW_BOX, CardType, card_type_of, format_card_number, format_expiry,
    without_whitespace,
};
use ndekoui_gpui::prelude::*;

pub const EXAMPLE_CARD: &str = "4242 4242 4242 4242";

const LONGEST_NUMBER: usize = 23;

fn mark_look() -> Look {
    Look::new()
        .h_4()
        .w_6()
        .flex_shrink_0()
        .overflow_hidden()
        .rounded(px(3.0))
}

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

pub struct CardMark {
    key: Key,
    card: CardType,
    look: Option<Look>,
}

component!(CardMark);

#[allow(dead_code)]
impl CardMark {
    #[track_caller]
    pub fn new(card: CardType) -> Self {
        Self {
            key: Key::here(),
            card,
            look: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for CardMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { card, look, .. } = self;

        let caller_looks = look.unwrap_or_default();
        let looks = cn([mark_look(), caller_looks]);
        div()
            .look(looks)
            .role(Role::Image)
            .aria_label(card.display_name())
            .child(paint::markup(CARD_IMAGE_VIEW_BOX, card.image()))
    }
}

pub struct CardGlyph {
    key: Key,
    card: Option<CardType>,
}

component!(CardGlyph);
ndekoui_gpui::default_new!(CardGlyph);

#[allow(dead_code)]
impl CardGlyph {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            card: None,
        }
    }

    pub fn card(mut self, card: CardType) -> Self {
        self.card = Some(card);
        self
    }
}

impl RenderOnce for CardGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { card, .. } = self;

        let Some(card) = card else {
            return CreditCardIcon::new()
                .look(Look::new().text_color(theme().muted_foreground).size_4())
                .into_any_element();
        };
        CardMark::new(card).into_any_element()
    }
}

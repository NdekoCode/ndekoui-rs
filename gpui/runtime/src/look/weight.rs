//! The medium weight of the system font, which macOS files at 530 and GPUI would draw as regular.

use gpui::{FontWeight, TextStyleRefinement, Window};

use crate::theme::FONT;

const HAS_ODD_MEDIUM: bool = cfg!(any(target_os = "macos", target_os = "ios"));
/// Above 500, the search goes to the next heavier face, and that face is the medium one.
const SYSTEM_MEDIUM: FontWeight = FontWeight(510.0);

/// The weight to ask for so that `family` shows `weight`.
fn asked_weight(weight: FontWeight, family: &str) -> FontWeight {
    let is_medium = weight == FontWeight::MEDIUM || weight == SYSTEM_MEDIUM;
    if !is_medium {
        return weight;
    }
    let is_system = HAS_ODD_MEDIUM && family == FONT;
    if is_system {
        return SYSTEM_MEDIUM;
    }
    FontWeight::MEDIUM
}

/// The weight that some words of an element ask for.
pub(super) fn weight_of_words(
    weight: FontWeight,
    around: &TextStyleRefinement,
    window: &Window,
) -> FontWeight {
    match &around.font_family {
        Some(family) => asked_weight(weight, family),
        None => asked_weight(weight, &window.text_style().font_family),
    }
}

/// A family of its own changes what the weight from above has to be, so both are looked at.
pub(super) fn fit_weight(text: &mut TextStyleRefinement, window: &Window) {
    let is_untouched = text.font_weight.is_none() && text.font_family.is_none();
    if is_untouched {
        return;
    }
    let weight = text.font_weight;
    let weight = weight.unwrap_or_else(|| window.text_style().font_weight);
    text.font_weight = Some(weight_of_words(weight, text, window));
}

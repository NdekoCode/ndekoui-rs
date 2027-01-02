//! A family that a browser does not have. GPUI stops there, since none of its own stand-ins exists
//! in a browser either.

use gpui::{TextStyleRefinement, Window};

use crate::theme::{FONT, MONO};

const HAS_SYSTEM_FONTS: bool = !cfg!(target_family = "wasm");

/// Turns a family the app did not load into the font of the theme.
pub(super) fn fit_family(text: &mut TextStyleRefinement, window: &Window) {
    if HAS_SYSTEM_FONTS {
        return;
    }
    let Some(family) = &text.font_family else {
        return;
    };
    let is_of_theme = family == FONT || family == MONO;
    if is_of_theme {
        return;
    }
    let loaded = window.text_system().all_font_names();
    let is_loaded = loaded.iter().any(|name| name == family.as_ref());
    if is_loaded {
        return;
    }
    text.font_family = Some(FONT.into());
}

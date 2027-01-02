use ndekoui_gpui::prelude::*;

/// The picture to crop before someone picks one: two assets of the app, one for each theme.
pub fn use_placeholder_image() -> Option<String> {
    let is_dark = theme().card.l < 0.5;
    if is_dark {
        return Some("images/crop-placeholder-dark.svg".to_string());
    }
    Some("images/crop-placeholder.svg".to_string())
}

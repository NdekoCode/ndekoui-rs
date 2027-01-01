use ndekoui_gpui::prelude::*;

#[track_caller]
pub fn use_svg_id(window: &mut Window, cx: &mut App, name: &str) -> String {
    let id = use_id(window, cx);
    let safe_id: String = id
        .chars()
        .filter(|character| {
            character.is_ascii_alphanumeric() || *character == '_' || *character == '-'
        })
        .collect();
    format!("{name}-{safe_id}")
}

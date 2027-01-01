//! The names that the rules of `ndekoui-core` know the keys by: those of a web page.

use gpui::Keystroke;

fn named(key: &str) -> Option<&'static str> {
    let name = match key {
        "enter" => "Enter",
        "escape" => "Escape",
        "tab" => "Tab",
        "space" => " ",
        "backspace" => "Backspace",
        "delete" => "Delete",
        "insert" => "Insert",
        "home" => "Home",
        "end" => "End",
        "pageup" => "PageUp",
        "pagedown" => "PageDown",
        "left" => "ArrowLeft",
        "right" => "ArrowRight",
        "up" => "ArrowUp",
        "down" => "ArrowDown",
        _ => return None,
    };
    Some(name)
}

/// The web name of a key, or the character it types.
pub fn web_key(keystroke: &Keystroke) -> String {
    if let Some(name) = named(&keystroke.key) {
        return name.to_string();
    }
    let typed = keystroke.key_char.as_ref();
    let printed = typed.filter(|typed| !typed.contains(char::is_control));
    printed.unwrap_or(&keystroke.key).clone()
}

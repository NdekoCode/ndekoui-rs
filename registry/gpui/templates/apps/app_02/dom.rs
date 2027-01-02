use gpui::KeyDownEvent;
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::page;

#[derive(Clone, Copy, PartialEq)]
pub enum Caret {
    Kept,
    Start,
    End,
}

pub fn focus_later(selector: String, caret: Caret) {
    match caret {
        Caret::Kept => page::focus_on(&selector),
        Caret::Start => page::select_range_on(&selector, 0, 0),
        Caret::End => page::caret_at_end_on(&selector),
    }
}

pub fn block_field(id: u32) -> String {
    format!("[data-block-field=\"{id}\"]")
}

/// Where the caret is, in the UTF-16 units the notebook counts in.
pub fn with_caret(id: u32, text: String, then: impl FnOnce(usize) + 'static) {
    let field = block_field(id);
    page::with_selection_on(&field, move |start, _| {
        let before = text.chars().take(start);
        let caret = before.map(char::len_utf16).sum();
        then(caret);
    });
}

pub fn has_command(event: &KeyDownEvent) -> bool {
    let modifiers = event.keystroke.modifiers;
    modifiers.control || modifiers.platform
}

pub fn hold_typing(event: &KeyDownEvent) {
    let is_escape = html::key_of(&event) == WebKey::Escape;
    if !is_escape {
        stop_propagation();
    }
}

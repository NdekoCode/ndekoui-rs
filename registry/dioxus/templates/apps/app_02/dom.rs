use dioxus::prelude::*;

const FOCUS: &str = r#"
const [selector, edge] = await dioxus.recv();
requestAnimationFrame(() => {
  const target = document.querySelector(selector);
  target?.focus();
  if (edge === "none") return;
  const caret = edge === "end" ? (target?.value?.length ?? 0) : 0;
  target?.setSelectionRange?.(caret, caret);
});
"#;

const CARET: &str = "return document.activeElement?.selectionStart ?? 0;";

#[derive(Clone, Copy, PartialEq)]
pub enum Caret {
    Kept,
    Start,
    End,
}

fn edge_of(caret: Caret) -> &'static str {
    match caret {
        Caret::Kept => "none",
        Caret::Start => "start",
        Caret::End => "end",
    }
}

pub fn focus_later(selector: String, caret: Caret) {
    let script = document::eval(FOCUS);
    let _ = script.send((selector, edge_of(caret)));
}

pub fn block_field(id: u32) -> String {
    format!("[data-block-field=\"{id}\"]")
}

pub fn with_caret(_event: &KeyboardEvent, then: impl FnOnce(usize) + 'static) {
    let reading = async move {
        let caret = document::eval(CARET).join::<usize>().await;
        then(caret.unwrap_or(0));
    };
    spawn(reading);
}

pub fn has_command(event: &KeyboardEvent) -> bool {
    let modifiers = event.modifiers();
    modifiers.ctrl() || modifiers.meta()
}

pub fn hold_typing(event: &KeyboardEvent) {
    let is_escape = event.key() == Key::Escape;
    if !is_escape {
        event.stop_propagation();
    }
}

#![allow(dead_code, reason = "an item uses only some of the helpers")]

use dioxus::prelude::*;

const READ_SELECTION: &str = r#"
const field = document.getElementById("__ID__");
dioxus.send([field?.selectionStart ?? 0, field?.selectionEnd ?? 0]);
"#;

const SELECT_RANGE: &str = r#"
const field = document.getElementById("__ID__");
let hasTyped = false;
const noteTyping = () => { hasTyped = true; };
field?.addEventListener("input", noteTyping);
const place = () => {
  field?.removeEventListener("input", noteTyping);
  if (hasTyped) return;
  const shown = document.getElementById("__ID__");
  shown?.focus();
  shown?.setSelectionRange?.(__START__, __END__);
};
requestAnimationFrame(() => requestAnimationFrame(place));
"#;

const SCROLL_TO: &str = r#"
document.getElementById("__ID__")?.scrollIntoView({ block: "nearest", behavior: "smooth" });
"#;

pub fn with_selection(id: &str, then: impl FnOnce(usize, usize) + 'static) {
    let script = READ_SELECTION.replace("__ID__", id);
    let mut answer = document::eval(&script);
    spawn(async move {
        let selection = answer.recv::<(usize, usize)>().await;
        if let Ok((start, end)) = selection {
            then(start, end);
        }
    });
}

pub fn select_range(id: &str, start: usize, end: usize) {
    let with_id = SELECT_RANGE.replace("__ID__", id);
    let with_start = with_id.replace("__START__", &start.to_string());
    let script = with_start.replace("__END__", &end.to_string());
    let _ = document::eval(&script);
}

pub fn scroll_to(id: &str) {
    let script = SCROLL_TO.replace("__ID__", id);
    let _ = document::eval(&script);
}

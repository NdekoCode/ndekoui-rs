use dioxus::prelude::*;

const FOCUS: &str = r#"
const place = document.getElementById("__ID__");
place?.focus({ preventScroll: true });
place?.scrollIntoView({ block: "nearest" });
"#;

pub fn focus_on(id: &str) {
    let script = FOCUS.replace("__ID__", id);
    let _ = document::eval(&script);
}

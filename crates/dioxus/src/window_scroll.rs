use dioxus::prelude::*;

const SCROLL_WINDOW_TO: &str = r#"
const top = await dioxus.recv();
const behavior = await dioxus.recv();
window.scrollTo({ top, behavior });
"#;

pub fn scroll_window_to(top: f64, behavior: &str) {
    let scroll = document::eval(SCROLL_WINDOW_TO);
    let sent_top = scroll.send(top);
    if sent_top.is_err() {
        return;
    }
    let _ = scroll.send(behavior.to_string());
}

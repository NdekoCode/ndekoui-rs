//! The page's clipboard, reached with `document::eval`, so it works the
//! same where Dioxus runs Rust outside the webview.

use dioxus::prelude::*;

/// Writes the text it receives to the clipboard, and sends whether the
/// browser accepted.
const WRITE_TO_CLIPBOARD: &str = r#"
const text = await dioxus.recv();
let hasWritten = false;
try {
  await navigator.clipboard.writeText(text);
  hasWritten = true;
} catch {
  hasWritten = false;
}
dioxus.send(hasWritten);
"#;

/// Writes `text` to the clipboard, and says whether the browser accepted.
/// A page that has no clipboard, such as one served without HTTPS, refuses.
pub async fn write_text(text: String) -> bool {
    let mut clipboard = document::eval(WRITE_TO_CLIPBOARD);
    let sent = clipboard.send(text);
    if sent.is_err() {
        return false;
    }
    let written = clipboard.recv::<bool>().await;
    written.unwrap_or(false)
}

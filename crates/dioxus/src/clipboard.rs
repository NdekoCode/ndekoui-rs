use dioxus::prelude::*;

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

pub async fn write_text(text: String) -> bool {
    let mut clipboard = document::eval(WRITE_TO_CLIPBOARD);
    let sent = clipboard.send(text);
    if sent.is_err() {
        return false;
    }
    let written = clipboard.recv::<bool>().await;
    written.unwrap_or(false)
}

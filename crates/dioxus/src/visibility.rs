//! Whether the page shows, as `document.visibilityState` reads it, so the
//! parts that play on their own can hold while nobody sees them.

use dioxus::core::spawn_forever;
use dioxus::prelude::*;

/// Sends whether the page shows, then sends it again each time it changes.
/// It runs for as long as the app does. A script reads it, since Dioxus
/// desktop and mobile run Rust outside the webview.
const FOLLOW_VISIBILITY: &str = r#"
const send = () => {
  dioxus.send(document.visibilityState === "visible");
};
send();
document.addEventListener("visibilitychange", send);
await dioxus.recv();
"#;

/// Whether the page shows, as the app last saw it.
static PAGE_VISIBILITY: GlobalSignal<bool> = Signal::global(|| true);
/// Whether a component has started following the page.
static IS_FOLLOWED: GlobalSignal<bool> = Signal::global(|| false);

/// `useDocumentVisible`: whether the page shows. It is `true` while the app
/// is first drawn, as on the server, then follows the page as its tab hides
/// and shows again.
pub fn use_document_visible() -> ReadSignal<bool> {
    // Effects run after mount, and never on the server.
    use_effect(follow_once);
    use_hook(read_visibility)
}

/// Whether the page shows, read-only. Each one is kept until its component
/// goes away, so a component makes it once rather than on every render.
fn read_visibility() -> ReadSignal<bool> {
    let visibility = PAGE_VISIBILITY.signal();
    ReadSignal::new(visibility)
}

/// Starts following the page, once for the whole app.
fn follow_once() {
    let is_followed = *IS_FOLLOWED.peek();
    if is_followed {
        return;
    }
    *IS_FOLLOWED.write() = true;
    spawn_forever(follow_visibility());
}

async fn follow_visibility() {
    let mut script = document::eval(FOLLOW_VISIBILITY);
    loop {
        let received = script.recv::<bool>().await;
        let Ok(is_shown) = received else {
            return;
        };
        let is_same = *PAGE_VISIBILITY.peek() == is_shown;
        if is_same {
            continue;
        }
        *PAGE_VISIBILITY.write() = is_shown;
    }
}

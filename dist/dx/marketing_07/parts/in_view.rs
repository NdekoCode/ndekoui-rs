use dioxus::document::Eval;
use dioxus::prelude::*;

/// Where the script takes the CSS selector of the element it watches.
const SELECTOR_SLOT: &str = "__SELECTOR__";

/// Where the script takes the share of the element that counts as shown.
const AMOUNT_SLOT: &str = "__AMOUNT__";

/// Sends whether the element shows each time it crosses the share of its
/// box on screen, until it receives anything. It waits up to a second of
/// frames for the element, whose mark may come only once it has mounted.
const WATCH_VIEW: &str = r#"
let element = null;
for (let frame = 0; frame < 60 && !element; frame += 1) {
  await new Promise(requestAnimationFrame);
  element = document.querySelector(`__SELECTOR__`);
}
if (!element) {
  return;
}
function follow(entries) {
  const latest = entries.at(-1);
  if (latest) {
    dioxus.send(latest.isIntersecting);
  }
}
const observer = new IntersectionObserver(follow, { threshold: __AMOUNT__ });
observer.observe(element);
await dioxus.recv();
observer.disconnect();
"#;

/// Stops watching when the component that watches goes away.
struct ViewWatch {
    watch: Eval,
}

impl Drop for ViewWatch {
    fn drop(&mut self) {
        // Any message stops the script, and a page already gone has
        // nothing left to stop.
        let _ = self.watch.send(false);
    }
}

async fn follow_view(selector: String, amount: f64, mut is_in_view: Signal<bool>) {
    let threshold = amount.to_string();
    let script = WATCH_VIEW.replace(SELECTOR_SLOT, &selector);
    let script = script.replace(AMOUNT_SLOT, &threshold);
    let watch = document::eval(&script);
    let mut view = ViewWatch { watch };
    loop {
        let received = view.watch.recv::<bool>().await;
        let Ok(is_shown) = received else {
            break;
        };
        is_in_view.set(is_shown);
    }
}

/// Whether at least `amount` of the element the CSS `selector` finds is on
/// screen, as motion's `useInView` with an `amount` reads it: `false` until
/// it first shows, then it follows the element in and out of the window.
/// It is `false` on the server.
pub fn use_in_view(selector: String, amount: f64) -> Signal<bool> {
    let is_in_view = use_signal(|| false);
    // Effects run after mount, and never on the server.
    use_effect(move || {
        let watched = selector.clone();
        spawn(follow_view(watched, amount, is_in_view));
    });
    is_in_view
}

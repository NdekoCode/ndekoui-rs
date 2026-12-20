//! The keys and presses the card demos answer.

use dioxus::document::Eval;
use dioxus::prelude::*;

/// The step an arrow key asks for along a row: -1 for Left, 1 for Right,
/// 0 for any other key.
pub fn side_step_of(key: &Key) -> i32 {
    match key {
        Key::ArrowLeft => -1,
        Key::ArrowRight => 1,
        _ => 0,
    }
}

/// Where the scripts take the CSS selector of the element they act on.
const SELECTOR_SLOT: &str = "__SELECTOR__";

/// Before a deck turns from the keyboard, the group takes the focus a card
/// holds, so the next arrow key still reaches it.
const HOLD_FOCUS: &str = r#"
const group = document.querySelector(`__SELECTOR__`);
const focused = document.activeElement;
if (!group || !(focused instanceof Element)) {
  return;
}
const card = focused.closest("li");
if (card && group.contains(card)) {
  group.focus();
}
"#;

/// Sends a message each time the keyboard brings focus into the element
/// from outside it, until it receives anything.
const WATCH_ARRIVAL: &str = r#"
const element = document.querySelector(`__SELECTOR__`);
if (!element) {
  return;
}
function report(event) {
  const isKeyboardFocus = event.target.matches(":focus-visible");
  const cameFromInside = element.contains(event.relatedTarget);
  if (isKeyboardFocus && !cameFromInside) {
    dioxus.send(true);
  }
}
element.addEventListener("focusin", report);
await dioxus.recv();
element.removeEventListener("focusin", report);
"#;

/// A card that goes behind the others turns inert and would drop the focus
/// it holds. Before a deck turns from the keyboard, the group the CSS
/// `selector` finds takes the focus, so the next arrow key still reaches
/// it. A script does it in the page, since Dioxus desktop and mobile run
/// Rust outside the webview.
pub fn hold_focus_outside_cards(selector: &str) {
    let script = HOLD_FOCUS.replace(SELECTOR_SLOT, selector);
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&script);
}

/// Stops listening when the component that listens goes away.
struct ArrivalWatch {
    watch: Eval,
}

impl Drop for ArrivalWatch {
    fn drop(&mut self) {
        // Any message stops the script, and a page already gone has
        // nothing left to stop.
        let _ = self.watch.send(false);
    }
}

async fn follow_arrivals(selector: String, on_arrival: Callback<()>) {
    let script = WATCH_ARRIVAL.replace(SELECTOR_SLOT, &selector);
    let watch = document::eval(&script);
    let mut arrivals = ArrivalWatch { watch };
    loop {
        let received = arrivals.watch.recv::<bool>().await;
        if received.is_err() {
            break;
        }
        on_arrival.call(());
    }
}

/// Runs `on_arrival` each time the keyboard brings focus into the element
/// the CSS `selector` finds from outside it, not when focus moves within
/// it. Nothing runs on the server.
pub fn use_keyboard_arrival(selector: String, on_arrival: Callback<()>) {
    // Effects run after mount, and never on the server.
    use_effect(move || {
        let watched = selector.clone();
        spawn(follow_arrivals(watched, on_arrival));
    });
}

/// Where the script takes the share of the element that counts as shown.
const AMOUNT_SLOT: &str = "__AMOUNT__";

/// Sends whether the element shows each time it crosses the share of its
/// box on screen, until it receives anything.
const WATCH_VIEW: &str = r#"
const element = document.querySelector(`__SELECTOR__`);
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

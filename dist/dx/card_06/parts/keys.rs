use dioxus::document::Eval;
use dioxus::prelude::*;

pub fn side_step_of(key: &Key) -> i32 {
    match key {
        Key::ArrowLeft => -1,
        Key::ArrowRight => 1,
        _ => 0,
    }
}

const SELECTOR_SLOT: &str = "__SELECTOR__";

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

pub fn hold_focus_outside_cards(selector: &str) {
    let script = HOLD_FOCUS.replace(SELECTOR_SLOT, selector);
    let _ = document::eval(&script);
}

struct ArrivalWatch {
    watch: Eval,
}

impl Drop for ArrivalWatch {
    fn drop(&mut self) {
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

pub fn use_keyboard_arrival(selector: String, on_arrival: Callback<()>) {
    use_effect(move || {
        let watched = selector.clone();
        spawn(follow_arrivals(watched, on_arrival));
    });
}

const AMOUNT_SLOT: &str = "__AMOUNT__";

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

struct ViewWatch {
    watch: Eval,
}

impl Drop for ViewWatch {
    fn drop(&mut self) {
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

pub fn use_in_view(selector: String, amount: f64) -> Signal<bool> {
    let is_in_view = use_signal(|| false);
    use_effect(move || {
        let watched = selector.clone();
        spawn(follow_view(watched, amount, is_in_view));
    });
    is_in_view
}

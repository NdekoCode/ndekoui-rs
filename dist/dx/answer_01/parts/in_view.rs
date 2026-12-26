use dioxus::document::Eval;
use dioxus::prelude::*;

const SELECTOR_SLOT: &str = "__SELECTOR__";

const AMOUNT_SLOT: &str = "__AMOUNT__";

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

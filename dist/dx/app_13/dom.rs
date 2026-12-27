use dioxus::prelude::*;

// NOTE: the wait lets a menu or a sheet finish closing and give its focus back.
const LAND: &str = r#"
const landings = await dioxus.recv();
const isReachable = (element) => {
  const hasBox = element.offsetWidth > 0;
  const isOff = element.matches(":disabled");
  const isBehind = element.closest("[inert]") !== null;
  const isUsable = !isOff && !isBehind;
  return hasBox && isUsable;
};
setTimeout(() => {
  const active = document.activeElement ?? document.body;
  const isNowhere = active === document.body;
  const isKept = !isNowhere && isReachable(active);
  if (isKept) return;
  const found = landings.map((selector) => document.querySelector(selector));
  const targets = found.filter((element) => element !== null);
  const target = targets.find(isReachable);
  const preventScroll = target?.matches("main") ?? false;
  target?.focus({ preventScroll });
}, 250);
"#;

pub fn keep_focus(mut landings: Vec<String>) {
    landings.push("main".to_string());
    let script = document::eval(LAND);
    let _ = script.send(landings);
}

const FOCUS: &str = r#"
const selector = await dioxus.recv();
requestAnimationFrame(() => document.querySelector(selector)?.focus());
"#;

pub fn focus_later(selector: &'static str) {
    let script = document::eval(FOCUS);
    let _ = script.send(selector);
}

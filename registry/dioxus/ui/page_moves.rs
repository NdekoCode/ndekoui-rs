#![allow(dead_code, reason = "an item uses only some of the helpers")]

use dioxus::prelude::*;

const FOCUS_ON: &str = r#"
requestAnimationFrame(() => document.getElementById("__ID__")?.focus());
"#;

const REVEAL_IN: &str = r#"
requestAnimationFrame(() => {
  const box = document.getElementById("__BOX__");
  const target = document.getElementById("__ID__");
  if (!box || !target) return;
  const frame = box.getBoundingClientRect();
  const place = target.getBoundingClientRect();
  const gap = __GAP__;
  const above = place.top - gap - frame.top;
  const below = place.bottom + gap - frame.bottom;
  if (above < 0) box.scrollTop += above;
  else if (below > 0) box.scrollTop += below;
});
"#;

const SCROLL_TO_START: &str = r#"
const box = document.getElementById("__BOX__");
const target = document.getElementById("__ID__");
if (box && target) {
  const offset = target.getBoundingClientRect().top - box.getBoundingClientRect().top;
  const isCalm = matchMedia("(prefers-reduced-motion: reduce)").matches;
  box.scrollTo({
    top: box.scrollTop + offset - __GAP__,
    behavior: isCalm ? "instant" : "smooth",
  });
}
"#;

fn run(script: &str, box_id: &str, id: &str, gap: f64) {
    let with_box = script.replace("__BOX__", box_id);
    let with_id = with_box.replace("__ID__", id);
    let script = with_id.replace("__GAP__", &gap.to_string());
    let _ = document::eval(&script);
}

pub fn focus_on(id: &str) {
    let script = FOCUS_ON.replace("__ID__", id);
    let _ = document::eval(&script);
}

pub fn reveal_in(box_id: &str, id: &str, gap: f64) {
    run(REVEAL_IN, box_id, id, gap);
}

pub fn scroll_to_start(box_id: &str, id: &str, gap: f64) {
    run(SCROLL_TO_START, box_id, id, gap);
}

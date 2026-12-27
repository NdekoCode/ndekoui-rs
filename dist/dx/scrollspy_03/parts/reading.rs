#![allow(dead_code, reason = "an item uses only some of the helpers")]

use dioxus::prelude::*;

pub const TOP_GAP: f64 = 20.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reading {
    pub index: usize,
    pub share: f64,
}

pub fn reading_of(tops: &[f64], scroll_top: f64, longest: f64) -> Reading {
    let line = scroll_top + TOP_GAP + 4.0;
    let passed = tops.iter().filter(|top| **top <= line).count();
    let mut index = passed.saturating_sub(1);
    let is_at_end = longest > 0.0 && scroll_top >= longest - 2.0;
    if is_at_end {
        index = tops.len().saturating_sub(1);
    }
    let mut share = 1.0;
    if longest > 0.0 {
        share = (scroll_top / longest).clamp(0.0, 1.0);
    }
    Reading { index, share }
}

pub fn section_id_of(base: &str, index: usize) -> String {
    format!("{base}-section-{index}")
}

const MEASURE: &str = r#"
const box = document.getElementById("__BOX__");
if (box) {
  const frame = box.getBoundingClientRect().top;
  const marks = [...box.querySelectorAll("[data-section]")];
  const tops = marks.map(
    (mark) => mark.parentElement.getBoundingClientRect().top - frame + box.scrollTop,
  );
  dioxus.send([tops, box.scrollTop, box.scrollHeight - box.clientHeight]);
}
"#;

pub fn follow(box_id: &str, mut reading: Signal<Reading>) {
    let script = MEASURE.replace("__BOX__", box_id);
    let mut answer = document::eval(&script);
    spawn(async move {
        let measured = answer.recv::<(Vec<f64>, f64, f64)>().await;
        if let Ok((tops, scroll_top, longest)) = measured {
            let next = reading_of(&tops, scroll_top, longest);
            if next != *reading.peek() {
                reading.set(next);
            }
        }
    });
}

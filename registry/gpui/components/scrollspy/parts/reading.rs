use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;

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

/// Goes in a section: `measure_script` finds where the sections of a box start by it.
pub fn section_mark(base: &str, index: usize) -> impl IntoElement + use<> {
    page::name_place(format!("section-{base}={index}"))
}

pub fn follow(box_id: &str, reading: Signal<Reading>) {
    let answer = measure_script(box_id);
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

fn measure_script(box_id: &str) -> Script {
    let sections = format!("[data-section-{box_id}]");
    Script::run(move |item| async move {
        if let Some(reading) = page::reading_of(&sections) {
            let _ = item.send(reading);
        }
    })
}

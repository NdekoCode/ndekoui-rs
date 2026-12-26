#![allow(dead_code, reason = "an item uses only some of the helpers")]

use leptos::prelude::*;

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

pub fn follow(box_id: &str, reading: RwSignal<Reading>) {
    let Some(frame) = document().get_element_by_id(box_id) else {
        return;
    };
    let Ok(sections) = frame.query_selector_all("[data-section]") else {
        return;
    };
    let frame_top = frame.get_bounding_client_rect().top();
    let scroll_top = f64::from(frame.scroll_top());
    let mut tops = Vec::new();
    for index in 0..sections.length() {
        let section = sections.item(index);
        let element = section.and_then(|section| section.parent_element());
        if let Some(element) = element {
            let top = element.get_bounding_client_rect().top();
            tops.push(top - frame_top + scroll_top);
        }
    }
    let longest = f64::from(frame.scroll_height() - frame.client_height());
    let next = reading_of(&tops, scroll_top, longest);
    if next != reading.get_untracked() {
        reading.set(next);
    }
}

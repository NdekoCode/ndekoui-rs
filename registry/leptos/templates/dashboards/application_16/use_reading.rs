use leptos::ev::{KeyboardEvent, PointerEvent};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;

use super::chart_math::clamp;
use super::roving::roving_target_of;

/// A line has a point at each edge of its plot; bars have a column each, so a pointer lands on
/// the column under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadingMode {
    Point,
    Column,
}

fn index_at_of(ratio: f64, count: usize, mode: ReadingMode) -> usize {
    let last_index = count.saturating_sub(1) as f64;
    if mode == ReadingMode::Point {
        let scaled = ratio * last_index;
        let nearest = scaled.round();
        let bounded = clamp(nearest, 0.0, last_index);
        return bounded as usize;
    }
    let columns = count as f64;
    let scaled = ratio * columns;
    let under = scaled.floor();
    let bounded = clamp(under, 0.0, last_index);
    bounded as usize
}

fn shown_of(reading: Option<usize>, count: usize) -> usize {
    let last_index = count.saturating_sub(1);
    let wanted = reading.unwrap_or(last_index);
    wanted.min(last_index)
}

fn ratio_of(event: &PointerEvent) -> Option<f64> {
    let target = event.current_target()?;
    let element = target.dyn_into::<Element>().ok()?;
    let rect = element.get_bounding_client_rect();
    let x = f64::from(event.client_x());
    let offset = x - rect.left();
    let ratio = offset / rect.width();
    Some(ratio)
}

/// What a plot reads out: the position under the pointer or the one the arrow keys reached,
/// and the last position when nobody reads. The plot is the one tab stop of its chart.
#[derive(Clone, Copy)]
pub struct Reading {
    count: Signal<usize>,
    mode: ReadingMode,
    reading: RwSignal<Option<usize>>,
}

impl Reading {
    pub fn shown_index(&self) -> usize {
        let count = self.count.get();
        let reading = self.reading.get();
        shown_of(reading, count)
    }

    pub fn is_reading(&self) -> bool {
        let reading = self.reading.get();
        reading.is_some()
    }

    pub fn read_from_pointer(&self, event: &PointerEvent) {
        let Some(ratio) = ratio_of(event) else {
            return;
        };
        let count = self.count.get_untracked();
        let index = index_at_of(ratio, count, self.mode);
        self.reading.set(Some(index));
    }

    pub fn read_from_keys(&self, event: &KeyboardEvent) {
        let key = event.key();
        if key == "Escape" {
            self.reading.set(None);
            return;
        }
        let count = self.count.get_untracked();
        let reading = self.reading.get_untracked();
        let current = shown_of(reading, count);
        let next = roving_target_of(&key, current, count);
        let Some(next) = next else {
            return;
        };
        event.prevent_default();
        self.reading.set(Some(next));
    }

    pub fn stop_reading(&self) {
        self.reading.set(None);
    }
}

pub fn use_reading(count: Signal<usize>, mode: ReadingMode) -> Reading {
    Reading {
        count,
        mode,
        reading: RwSignal::new(None),
    }
}

use gpui::{FocusHandle, KeyDownEvent};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use super::chart_math::clamp;
use super::roving::roving_target_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadingMode {
    Point,
    Column,
}

fn index_at_of(ratio: f64, count: usize, mode: ReadingMode) -> usize {
    let last = count.saturating_sub(1);
    let last_index = last as f64;
    if mode == ReadingMode::Point {
        let scaled = ratio * last_index;
        let rounded = scaled.round();
        let kept = clamp(rounded, 0.0, last_index);
        return kept as usize;
    }
    let columns = count as f64;
    let scaled = ratio * columns;
    let floored = scaled.floor();
    let kept = clamp(floored, 0.0, last_index);
    kept as usize
}

async fn index_from(
    plot: Option<FocusHandle>,
    client_x: f64,
    count: usize,
    mode: ReadingMode,
) -> Option<usize> {
    let plot = plot?;
    let rect = page::rect_of(&plot).ok()?;
    let offset = client_x - rect.origin.x;
    let ratio = offset / rect.size.width;
    let index = index_at_of(ratio, count, mode);
    Some(index)
}

#[derive(Clone, Copy, PartialEq)]
pub struct Reading {
    pub shown_index: usize,
    pub is_reading: bool,
    count: usize,
    mode: ReadingMode,
    reading: Signal<Option<usize>>,
    plot: Signal<Option<FocusHandle>>,
}

impl Reading {
    pub fn mount(&self, event: FocusHandle) {
        let plot = self.plot;
        plot.set(Some(event));
    }

    pub fn read_from_pointer(&self, event: PointerEvent) {
        let client_x = event.client_coordinates().x;
        let plot = self.plot.peek().clone();
        let count = self.count;
        let mode = self.mode;
        let reading = self.reading;
        spawn(async move {
            let index = index_from(plot, client_x, count, mode).await;
            let Some(index) = index else {
                return;
            };
            reading.set(Some(index));
        });
    }

    pub fn read_from_keys(&self, event: KeyDownEvent) {
        let key = html::key_of(&event).to_string();
        let reading = self.reading;
        if key == "Escape" {
            reading.set(None);
            return;
        }
        let next = roving_target_of(&key, self.shown_index, self.count);
        let Some(next) = next else {
            return;
        };
        prevent_default();
        reading.set(Some(next));
    }

    pub fn stop_reading(&self) {
        let reading = self.reading;
        reading.set(None);
    }
}

#[track_caller]
pub fn use_reading(window: &mut Window, cx: &mut App, count: usize, mode: ReadingMode) -> Reading {
    let reading = use_signal(window, cx, || None::<usize>);
    let plot = use_signal(window, cx, || None::<FocusHandle>);
    let last_index = count.saturating_sub(1);
    let current = reading();
    let wanted = current.unwrap_or(last_index);
    let shown_index = wanted.min(last_index);
    Reading {
        shown_index,
        is_reading: current.is_some(),
        count,
        mode,
        reading,
        plot,
    }
}

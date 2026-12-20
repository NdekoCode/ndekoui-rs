use std::rc::Rc;

use dioxus::prelude::*;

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

/// The position a pointer at `client_x` reads in the plot.
async fn index_from(
    plot: Option<Rc<MountedData>>,
    client_x: f64,
    count: usize,
    mode: ReadingMode,
) -> Option<usize> {
    let plot = plot?;
    let rect = plot.get_client_rect().await.ok()?;
    let offset = client_x - rect.origin.x;
    let ratio = offset / rect.size.width;
    let index = index_at_of(ratio, count, mode);
    Some(index)
}

/// What a plot reads out: the position under the pointer or the one the arrow keys reached, and
/// the last position when nobody reads. The plot is the one tab stop of its chart.
#[derive(Clone, Copy, PartialEq)]
pub struct Reading {
    pub shown_index: usize,
    pub is_reading: bool,
    count: usize,
    mode: ReadingMode,
    reading: Signal<Option<usize>>,
    plot: Signal<Option<Rc<MountedData>>>,
}

impl Reading {
    /// The plot hands its `onmounted` event here, so a pointer can be placed in it.
    pub fn mount(&self, event: MountedEvent) {
        let mut plot = self.plot;
        plot.set(Some(event.data()));
    }

    pub fn read_from_pointer(&self, event: PointerEvent) {
        let client_x = event.client_coordinates().x;
        let plot = self.plot.peek().clone();
        let count = self.count;
        let mode = self.mode;
        let mut reading = self.reading;
        spawn(async move {
            let index = index_from(plot, client_x, count, mode).await;
            let Some(index) = index else {
                return;
            };
            reading.set(Some(index));
        });
    }

    pub fn read_from_keys(&self, event: KeyboardEvent) {
        let key = event.key().to_string();
        let mut reading = self.reading;
        if key == "Escape" {
            reading.set(None);
            return;
        }
        let next = roving_target_of(&key, self.shown_index, self.count);
        let Some(next) = next else {
            return;
        };
        event.prevent_default();
        reading.set(Some(next));
    }

    pub fn stop_reading(&self) {
        let mut reading = self.reading;
        reading.set(None);
    }
}

pub fn use_reading(count: usize, mode: ReadingMode) -> Reading {
    let reading = use_signal(|| None::<usize>);
    let plot = use_signal(|| None::<Rc<MountedData>>);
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

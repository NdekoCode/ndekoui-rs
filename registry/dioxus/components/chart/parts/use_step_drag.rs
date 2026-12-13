#![allow(dead_code, reason = "each chart uses only some of the drag handlers")]

use std::rc::Rc;

use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::time::now_ms;

use super::format::js_round;
use super::scale::{clamp, lerp, positions_to};
use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};

/// Keeps the pointer on the track under it while it drags, as `setPointerCapture` does in React.
const CAPTURE: &str = r#"
const point = document.elementFromPoint(__X__, __Y__);
const track = point?.closest('[role="slider"]');
try {
  track?.setPointerCapture(__POINTER__);
} catch (error) {}
"#;

/// `Columns` share the track equally and the handle sits in the middle of one; `Edges` are the
/// lines between columns, both ends included.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Placement {
    #[default]
    Columns,
    Edges,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Sample {
    time: f64,
    position: f64,
}

/// The left edge and the width of the track, read once when a drag starts.
#[derive(Clone, Copy, Debug, PartialEq)]
struct TrackBox {
    left: f64,
    width: f64,
}

/// After the hand lets go, the handle travels as far as its speed would carry it in this time.
const MOMENTUM_MS: f64 = 140.0;

/// A hand that stopped this long before letting go carries nothing.
const STILL_AFTER_MS: f64 = 90.0;

const FIRST_COAST_MS: f64 = 36.0;

/// Each position of a coast takes this much longer than the one before, so the handle slows to a stop.
const COAST_SLOWDOWN: f64 = 1.28;

const PAGE_STEP: i64 = 3;

/// How much of the newest reading of the speed is kept: one sample alone is too jumpy.
const SPEED_SMOOTHING: f64 = 0.6;

fn position_from(client_x: f64, track: TrackBox, count: usize, placement: Placement) -> f64 {
    let offset = client_x - track.left;
    let ratio = offset / track.width;
    if placement == Placement::Edges {
        let last_edge = count as f64 - 1.0;
        return ratio * last_edge;
    }
    let column = ratio * count as f64;
    column - 0.5
}

fn key_target_of(key: &str, index: i64, last_index: i64) -> Option<i64> {
    match key {
        "ArrowRight" | "ArrowUp" => Some(index + 1),
        "ArrowLeft" | "ArrowDown" => Some(index - 1),
        "PageUp" => Some(index + PAGE_STEP),
        "PageDown" => Some(index - PAGE_STEP),
        "Home" => Some(0),
        "End" => Some(last_index),
        _ => None,
    }
}

async fn track_box_of(track: Option<Rc<MountedData>>) -> Option<TrackBox> {
    let track = track?;
    let rect = track.get_client_rect().await.ok()?;
    let found = TrackBox {
        left: rect.origin.x,
        width: rect.size.width,
    };
    Some(found)
}

fn capture_pointer(event: &PointerEvent) {
    let point = event.client_coordinates();
    let pointer = event.pointer_id().to_string();
    let x = point.x.to_string();
    let y = point.y.to_string();
    let with_x = CAPTURE.replace("__X__", &x);
    let with_y = with_x.replace("__Y__", &y);
    let script = with_y.replace("__POINTER__", &pointer);
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&script);
}

/// A handle that moves from one position to the next under a hand: it catches on each position,
/// it keeps going for a moment when it is flicked, and the arrow keys move it one position at a
/// time. The track, which is the one tab stop, takes each handler and its `onmounted` event.
#[derive(Clone, Copy)]
pub struct StepDrag {
    count: usize,
    index: usize,
    on_index_change: Callback<usize>,
    placement: Placement,
    timeouts: Timeouts,
    dragging: Signal<bool>,
    track: Signal<Option<Rc<MountedData>>>,
    track_box: Signal<Option<TrackBox>>,
    last_sample: Signal<Option<Sample>>,
    speed: Signal<f64>,
}

impl StepDrag {
    pub fn is_dragging(&self) -> bool {
        let dragging = self.dragging;
        dragging()
    }

    pub fn mount(&self, event: MountedEvent) {
        let mut track = self.track;
        track.set(Some(event.data()));
    }

    fn last_index(&self) -> usize {
        self.count.saturating_sub(1)
    }

    fn index_at(&self, position: f64) -> usize {
        let nearest = position.round();
        let last_index = self.last_index() as f64;
        let clamped = clamp(nearest, 0.0, last_index);
        clamped as usize
    }

    fn move_to(&self, next: usize) {
        if next != self.index {
            self.on_index_change.call(next);
        }
    }

    /// Goes to a position through every one on the way, each a little later than the last.
    pub fn flick_to(&self, target: i64) {
        self.timeouts.clear_all();
        let last_index = self.last_index() as f64;
        let end = clamp(target as f64, 0.0, last_index);
        let stops = positions_to(self.index, end as usize);
        let mut delay = 0.0;
        let mut pace = FIRST_COAST_MS;
        for stop in stops {
            delay += pace;
            pace *= COAST_SLOWDOWN;
            let on_index_change = self.on_index_change;
            self.timeouts
                .schedule(move || on_index_change.call(stop), delay as u64);
        }
    }

    pub fn start_drag(&self, event: PointerEvent) {
        let button = event.trigger_button();
        let is_primary = button == Some(MouseButton::Primary);
        if !is_primary {
            return;
        }
        self.timeouts.clear_all();
        capture_pointer(&event);
        let drag = *self;
        let client_x = event.client_coordinates().x;
        let track = self.track.peek().clone();
        spawn(async move {
            let found = track_box_of(track).await;
            let Some(found) = found else {
                return;
            };
            let mut track_box = drag.track_box;
            let mut last_sample = drag.last_sample;
            let mut speed = drag.speed;
            let mut dragging = drag.dragging;
            track_box.set(Some(found));
            let position = position_from(client_x, found, drag.count, drag.placement);
            let time = now_ms();
            last_sample.set(Some(Sample { time, position }));
            speed.set(0.0);
            dragging.set(true);
            let next = drag.index_at(position);
            drag.move_to(next);
        });
    }

    pub fn drag(&self, event: PointerEvent) {
        let previous = *self.last_sample.peek();
        let Some(previous) = previous else {
            return;
        };
        let found = *self.track_box.peek();
        let Some(found) = found else {
            return;
        };
        let client_x = event.client_coordinates().x;
        let position = position_from(client_x, found, self.count, self.placement);
        let time = now_ms();
        let elapsed = time - previous.time;
        let mut speed = self.speed;
        if elapsed > 0.0 {
            let moved = position - previous.position;
            let latest = moved / elapsed;
            let current = *speed.peek();
            let smoothed = lerp(current, latest, SPEED_SMOOTHING);
            speed.set(smoothed);
        }
        let mut last_sample = self.last_sample;
        last_sample.set(Some(Sample { time, position }));
        let next = self.index_at(position);
        self.move_to(next);
    }

    pub fn end_drag(&self) {
        let previous = *self.last_sample.peek();
        let Some(previous) = previous else {
            return;
        };
        let mut last_sample = self.last_sample;
        let mut dragging = self.dragging;
        last_sample.set(None);
        dragging.set(false);
        let still_for = now_ms() - previous.time;
        if still_for > STILL_AFTER_MS {
            return;
        }
        let speed = *self.speed.peek();
        let carried = js_round(speed * MOMENTUM_MS);
        if carried != 0.0 {
            let index = self.index as f64;
            let target = index + carried;
            self.flick_to(target as i64);
        }
    }

    pub fn cancel_drag(&self) {
        let mut last_sample = self.last_sample;
        let mut dragging = self.dragging;
        last_sample.set(None);
        dragging.set(false);
    }

    pub fn press_key(&self, event: KeyboardEvent) {
        let key = event.key().to_string();
        let index = self.index as i64;
        let last_index = self.last_index() as i64;
        let target = key_target_of(&key, index, last_index);
        let Some(target) = target else {
            return;
        };
        event.prevent_default();
        self.timeouts.clear_all();
        let next = target.clamp(0, last_index);
        self.move_to(next as usize);
    }
}

pub fn use_step_drag(
    count: usize,
    index: usize,
    on_index_change: Callback<usize>,
    placement: Placement,
) -> StepDrag {
    let timeouts = use_timeouts();
    let dragging = use_signal(|| false);
    let track = use_signal(|| None);
    let track_box = use_signal(|| None);
    let last_sample = use_signal(|| None);
    let speed = use_signal(|| 0.0);
    StepDrag {
        count,
        index,
        on_index_change,
        placement,
        timeouts,
        dragging,
        track,
        track_box,
        last_sample,
        speed,
    }
}

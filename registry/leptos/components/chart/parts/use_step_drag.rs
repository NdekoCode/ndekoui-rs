#![allow(dead_code, reason = "each chart uses only some of the drag handlers")]

use leptos::ev::{KeyboardEvent, PointerEvent};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;

use super::format::js_round;
use super::scale::{clamp, lerp, positions_to};
use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};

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

fn track_of(event: &PointerEvent) -> Option<Element> {
    let target = event.current_target()?;
    target.dyn_into::<Element>().ok()
}

fn position_from(event: &PointerEvent, count: usize, placement: Placement) -> f64 {
    let Some(track) = track_of(event) else {
        return 0.0;
    };
    let rect = track.get_bounding_client_rect();
    let offset = event.client_x() as f64 - rect.left();
    let ratio = offset / rect.width();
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

/// A handle that moves from one position to the next under a hand: it catches on each position,
/// it keeps going for a moment when it is flicked, and the arrow keys move it one position at a
/// time. The track, which is the one tab stop, takes each handler.
#[derive(Clone, Copy)]
pub struct StepDrag {
    count: Signal<usize>,
    index: Signal<usize>,
    on_index_change: Callback<usize>,
    placement: Placement,
    timeouts: Timeouts,
    dragging: RwSignal<bool>,
    last_sample: StoredValue<Option<Sample>>,
    speed: StoredValue<f64>,
}

impl StepDrag {
    pub fn is_dragging(&self) -> bool {
        self.dragging.get()
    }

    fn last_index(&self) -> usize {
        let count = self.count.get_untracked();
        count.saturating_sub(1)
    }

    fn index_at(&self, position: f64) -> usize {
        let nearest = position.round();
        let last_index = self.last_index() as f64;
        let clamped = clamp(nearest, 0.0, last_index);
        clamped as usize
    }

    fn move_to(&self, next: usize) {
        let index = self.index.get_untracked();
        if next != index {
            self.on_index_change.run(next);
        }
    }

    /// Goes to a position through every one on the way, each a little later than the last.
    pub fn flick_to(&self, target: i64) {
        self.timeouts.clear_all();
        let last_index = self.last_index() as f64;
        let end = clamp(target as f64, 0.0, last_index);
        let index = self.index.get_untracked();
        let stops = positions_to(index, end as usize);
        let mut delay = 0.0;
        let mut pace = FIRST_COAST_MS;
        for stop in stops {
            delay += pace;
            pace *= COAST_SLOWDOWN;
            let on_index_change = self.on_index_change;
            self.timeouts
                .schedule(move || on_index_change.run(stop), delay as u64);
        }
    }

    pub fn start_drag(&self, event: &PointerEvent) {
        if event.button() != 0 {
            return;
        }
        self.timeouts.clear_all();
        if let Some(track) = track_of(event) {
            let _ = track.set_pointer_capture(event.pointer_id());
        }
        let count = self.count.get_untracked();
        let position = position_from(event, count, self.placement);
        let time = event.time_stamp();
        self.last_sample.set_value(Some(Sample { time, position }));
        self.speed.set_value(0.0);
        self.dragging.set(true);
        let next = self.index_at(position);
        self.move_to(next);
    }

    pub fn drag(&self, event: &PointerEvent) {
        let Some(previous) = self.last_sample.get_value() else {
            return;
        };
        let count = self.count.get_untracked();
        let position = position_from(event, count, self.placement);
        let time = event.time_stamp();
        let elapsed = time - previous.time;
        if elapsed > 0.0 {
            let moved = position - previous.position;
            let latest = moved / elapsed;
            let speed = self.speed.get_value();
            let smoothed = lerp(speed, latest, SPEED_SMOOTHING);
            self.speed.set_value(smoothed);
        }
        self.last_sample.set_value(Some(Sample { time, position }));
        let next = self.index_at(position);
        self.move_to(next);
    }

    pub fn end_drag(&self, event: &PointerEvent) {
        let Some(previous) = self.last_sample.get_value() else {
            return;
        };
        self.last_sample.set_value(None);
        self.dragging.set(false);
        let still_for = event.time_stamp() - previous.time;
        if still_for > STILL_AFTER_MS {
            return;
        }
        let speed = self.speed.get_value();
        let carried = js_round(speed * MOMENTUM_MS);
        if carried != 0.0 {
            let index = self.index.get_untracked() as f64;
            let target = index + carried;
            self.flick_to(target as i64);
        }
    }

    pub fn cancel_drag(&self) {
        self.last_sample.set_value(None);
        self.dragging.set(false);
    }

    pub fn press_key(&self, event: &KeyboardEvent) {
        let key = event.key();
        let index = self.index.get_untracked() as i64;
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
    count: Signal<usize>,
    index: Signal<usize>,
    on_index_change: Callback<usize>,
    placement: Placement,
) -> StepDrag {
    let timeouts = use_timeouts();
    StepDrag {
        count,
        index,
        on_index_change,
        placement,
        timeouts,
        dragging: RwSignal::new(false),
        last_sample: StoredValue::new(None),
        speed: StoredValue::new(0.0),
    }
}

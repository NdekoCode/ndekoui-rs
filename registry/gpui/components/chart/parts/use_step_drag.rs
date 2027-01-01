use gpui::{FocusHandle, KeyDownEvent};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;
use ndekoui_gpui::{html, page};

use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};

use super::format::js_round;
use super::scale::{clamp, lerp, positions_to};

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

#[derive(Clone, Copy, Debug, PartialEq)]
struct TrackBox {
    left: f64,
    width: f64,
}

const MOMENTUM_MS: f64 = 140.0;

const STILL_AFTER_MS: f64 = 90.0;

const FIRST_COAST_MS: f64 = 36.0;

const COAST_SLOWDOWN: f64 = 1.28;

const PAGE_STEP: i64 = 3;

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

async fn track_box_of(track: Option<FocusHandle>) -> Option<TrackBox> {
    let track = track?;
    let rect = page::rect_of(&track).ok()?;
    let found = TrackBox {
        left: rect.origin.x,
        width: rect.size.width,
    };
    Some(found)
}

#[derive(Clone)]
pub struct StepDrag {
    count: usize,
    index: usize,
    on_index_change: Callback<usize>,
    placement: Placement,
    timeouts: Timeouts,
    dragging: Signal<bool>,
    track: Signal<Option<FocusHandle>>,
    track_box: Signal<Option<TrackBox>>,
    last_sample: Signal<Option<Sample>>,
    speed: Signal<f64>,
}

impl StepDrag {
    pub fn is_dragging(&self) -> bool {
        let dragging = self.dragging;
        dragging()
    }

    pub fn mount(&self, event: FocusHandle) {
        let track = self.track;
        track.set(Some(event));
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
            let on_index_change = self.on_index_change.clone();
            self.timeouts
                .schedule(move || on_index_change.call(stop), delay as u64);
        }
    }

    pub fn start_drag(&self, event: PointerEvent) {
        let button = event.trigger_button();
        let is_primary = button == Some(MouseButton::Left);
        if !is_primary {
            return;
        }
        self.timeouts.clear_all();
        let drag = self.clone();
        let client_x = event.client_coordinates().x;
        let track = self.track.peek().clone();
        spawn(async move {
            let found = track_box_of(track).await;
            let Some(found) = found else {
                return;
            };
            let track_box = drag.track_box;
            let last_sample = drag.last_sample;
            let speed = drag.speed;
            let dragging = drag.dragging;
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
        let speed = self.speed;
        if elapsed > 0.0 {
            let moved = position - previous.position;
            let latest = moved / elapsed;
            let current = *speed.peek();
            let smoothed = lerp(current, latest, SPEED_SMOOTHING);
            speed.set(smoothed);
        }
        let last_sample = self.last_sample;
        last_sample.set(Some(Sample { time, position }));
        let next = self.index_at(position);
        self.move_to(next);
    }

    pub fn end_drag(&self) {
        let previous = *self.last_sample.peek();
        let Some(previous) = previous else {
            return;
        };
        let last_sample = self.last_sample;
        let dragging = self.dragging;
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
        let last_sample = self.last_sample;
        let dragging = self.dragging;
        last_sample.set(None);
        dragging.set(false);
    }

    pub fn press_key(&self, event: KeyDownEvent) {
        let key = html::key_of(&event).to_string();
        let index = self.index as i64;
        let last_index = self.last_index() as i64;
        let target = key_target_of(&key, index, last_index);
        let Some(target) = target else {
            return;
        };
        prevent_default();
        self.timeouts.clear_all();
        let next = target.clamp(0, last_index);
        self.move_to(next as usize);
    }
}

#[track_caller]
pub fn use_step_drag(
    window: &mut Window,
    cx: &mut App,
    count: usize,
    index: usize,
    on_index_change: Callback<usize>,
    placement: Placement,
) -> StepDrag {
    let timeouts = use_timeouts(window, cx);
    let dragging = use_signal(window, cx, || false);
    let track = use_signal(window, cx, || None);
    let track_box = use_signal(window, cx, || None);
    let last_sample = use_signal(window, cx, || None);
    let speed = use_signal(window, cx, || 0.0);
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

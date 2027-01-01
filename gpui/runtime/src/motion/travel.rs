use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use gpui::{App, Bounds, Pixels, Point, Window, px};
use gpui_base::motion::Interpolate;
use ndekoui_core::motion::Transition;

use super::carry::Mover;
use super::course::Course;
use super::stretch::{centred, stretched};
use crate::look::Look;
use crate::state::{CopyValue, use_hook};
use crate::time::now_ms;

const GROUP_PART: u64 = 0;

const LEAST_MOVE: Pixels = px(0.01);

type Boxes = HashMap<u64, Bounds<Pixels>>;

/// The elements that stand for one another: each new one starts from where the last one was drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TravelGroup {
    boxes: CopyValue<Boxes>,
    part: u64,
}

impl TravelGroup {
    pub fn part(self, key: &str) -> Self {
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        let part = hasher.finish();
        Self { part, ..self }
    }

    fn last_box(self) -> Option<Bounds<Pixels>> {
        self.boxes.with(|boxes| boxes.get(&self.part).copied())
    }

    fn keep_box(self, drawn: Bounds<Pixels>) {
        self.boxes.with_mut(|boxes| boxes.insert(self.part, drawn));
    }
}

#[track_caller]
pub fn use_travel_group(window: &mut Window, cx: &mut App) -> TravelGroup {
    let boxes = use_hook(window, cx, || CopyValue::new(Boxes::new()));
    TravelGroup {
        boxes,
        part: GROUP_PART,
    }
}

#[derive(Clone, Copy)]
struct TripRun {
    from: Bounds<Pixels>,
    to: Bounds<Pixels>,
    course: Course,
    started_at: f64,
}

impl TripRun {
    fn box_at(&self, now: f64) -> Bounds<Pixels> {
        let share = self.course.share(now - self.started_at);
        self.from.interpolate(&self.to, share as f32)
    }

    fn is_over(&self, now: f64) -> bool {
        self.course.is_over(now - self.started_at)
    }
}

struct Trip {
    transition: Transition,
    has_arrived: bool,
    run: Option<TripRun>,
}

/// One element of a group. `look()` goes on it, and `.carried(travel)` closes its chain.
#[derive(Clone, Copy, PartialEq)]
pub struct Travel {
    group: TravelGroup,
    trip: CopyValue<Trip>,
    keeps_size: bool,
}

impl Travel {
    /// The size on the way from the last box to this one.
    pub fn look(&self) -> Look {
        let run = self.trip.with(|trip| trip.run);
        let resized = run.filter(|_| !self.keeps_size);
        let Some(run) = resized else {
            return Look::new();
        };
        let drawn = run.box_at(now_ms());
        stretched(run.to.size, drawn.size)
    }

    fn arrive(self, arrived_at: Bounds<Pixels>, should_reduce_motion: bool) {
        self.trip.with_mut(|trip| trip.has_arrived = true);
        let Some(last) = self.group.last_box() else {
            return;
        };
        let mut from = last;
        if self.keeps_size {
            from.size = arrived_at.size;
        }
        let transition = self.trip.with(|trip| trip.transition);
        let has_duration = transition.milliseconds() > 0.0;
        let have_sizes = !from.is_empty() && !arrived_at.is_empty();
        let can_travel = has_duration && have_sizes && !should_reduce_motion;
        if !can_travel || is_same_box(from, arrived_at) {
            return;
        }
        let run = TripRun {
            from,
            to: arrived_at,
            course: Course::new(&transition),
            started_at: now_ms(),
        };
        self.trip.with_mut(|trip| trip.run = Some(run));
    }
}

fn is_same_box(first: Bounds<Pixels>, second: Bounds<Pixels>) -> bool {
    let moved = first.origin - second.origin;
    let grown = first.size - second.size;
    let gaps = [moved.x, moved.y, grown.width, grown.height];
    gaps.iter().all(|gap| gap.abs() <= LEAST_MOVE)
}

impl Mover for Travel {
    fn placed(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> Point<Pixels> {
        let has_arrived = self.trip.with(|trip| trip.has_arrived);
        if !has_arrived {
            self.arrive(bounds, cx.reduce_motion());
        }
        let Some(mut run) = self.trip.with(|trip| trip.run) else {
            self.group.keep_box(bounds);
            return Point::default();
        };
        window.request_animation_frame();
        let now = now_ms();
        if run.is_over(now) {
            self.trip.with_mut(|trip| trip.run = None);
            self.group.keep_box(run.to);
            return centred(run.to, bounds);
        }
        run.to.origin = bounds.origin;
        self.trip.with_mut(|trip| trip.run = Some(run));
        let drawn = run.box_at(now);
        self.group.keep_box(drawn);
        centred(drawn, bounds)
    }
}

#[track_caller]
pub fn use_travel(
    window: &mut Window,
    cx: &mut App,
    group: TravelGroup,
    transition: Transition,
) -> Travel {
    use_travel_sized(window, cx, group, transition, false)
}

/// Moves from the last box without taking its size.
#[track_caller]
pub fn use_position_travel(
    window: &mut Window,
    cx: &mut App,
    group: TravelGroup,
    transition: Transition,
) -> Travel {
    use_travel_sized(window, cx, group, transition, true)
}

#[track_caller]
fn use_travel_sized(
    window: &mut Window,
    cx: &mut App,
    group: TravelGroup,
    transition: Transition,
    keeps_size: bool,
) -> Travel {
    let trip = use_hook(window, cx, || {
        CopyValue::new(Trip {
            transition,
            has_arrived: false,
            run: None,
        })
    });
    trip.with_mut(|trip| trip.transition = transition);
    Travel {
        group,
        trip,
        keeps_size,
    }
}

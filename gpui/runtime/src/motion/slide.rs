use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use gpui::{App, Bounds, Pixels, Point, Window, px};
use ndekoui_core::motion::Transition;

use super::carry::Mover;
use super::course::Course;
use super::presence_list::PresenceItem;
use crate::state::{CopyValue, use_hook};
use crate::time::now_ms;

const LEAST_MOVE: Pixels = px(0.01);

#[derive(Clone, Copy)]
struct SlideRun {
    from: Point<Pixels>,
    course: Course,
    started_at: f64,
}

impl SlideRun {
    fn shift_at(&self, now: f64) -> Point<Pixels> {
        let done = self.course.share(now - self.started_at);
        let left = 1.0 - done;
        self.from * left as f32
    }

    fn is_over(&self, now: f64) -> bool {
        self.course.is_over(now - self.started_at)
    }
}

#[derive(Clone, Copy, Default)]
struct Slid {
    drawn_at: Point<Pixels>,
    change: u64,
    run: Option<SlideRun>,
}

#[derive(Default)]
struct Slides {
    layout: Option<String>,
    change: u64,
    course: Option<Course>,
    items: HashMap<u64, Slid>,
}

impl Slides {
    fn placed(&mut self, key: u64, at: Point<Pixels>, is_held: bool) -> Option<Point<Pixels>> {
        let now = now_ms();
        let is_known = self.items.contains_key(&key);
        let slid = self.items.entry(key).or_default();
        let was_there_before = is_known && slid.change + 1 == self.change;
        if was_there_before {
            let from = slid.drawn_at - at;
            let has_moved = from.x.abs() > LEAST_MOVE || from.y.abs() > LEAST_MOVE;
            let course = self.course.filter(|_| has_moved);
            slid.run = course.map(|course| SlideRun {
                from,
                course,
                started_at: now,
            });
        }
        slid.change = self.change;
        let is_over = slid.run.is_some_and(|run| run.is_over(now));
        if is_over || is_held {
            slid.run = None;
        }
        let shift = slid.run.map(|run| run.shift_at(now));
        slid.drawn_at = at + shift.unwrap_or_default();
        shift
    }
}

/// Lets the elements of a list slide to their new places when its layout changes.
#[derive(Clone, Copy, PartialEq)]
pub struct LayoutSlide {
    slides: CopyValue<Slides>,
}

impl LayoutSlide {
    /// Called on each draw with a text that changes when the places do.
    pub fn follow(&self, layout: &str, transition: &Transition, should_reduce_motion: bool) {
        self.slides.with_mut(|slides| {
            let is_same = slides.layout.as_deref() == Some(layout);
            if is_same {
                return;
            }
            let is_first = slides.layout.is_none();
            slides.layout = Some(layout.to_string());
            if is_first {
                return;
            }
            slides.change += 1;
            let has_duration = transition.milliseconds() > 0.0;
            let slides_there = has_duration && !should_reduce_motion;
            slides.course = slides_there.then(|| Course::new(transition));
        });
    }

    /// `child.carried(slide.item(key))`, for each element that can change places.
    pub fn item(&self, key: impl Hash) -> SlideItem {
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        SlideItem {
            slides: self.slides,
            key: hasher.finish(),
            is_held: false,
        }
    }

    /// The item of a row of a presence list, which stays still once the row is popped.
    pub fn row<K: Hash, T>(&self, row: &PresenceItem<K, T>) -> SlideItem {
        let is_popped = row.presence.is_popped();
        self.item(&row.key).held(is_popped)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct SlideItem {
    slides: CopyValue<Slides>,
    key: u64,
    is_held: bool,
}

impl SlideItem {
    /// A held element does not slide: a drag keeps it under the pointer.
    pub fn held(self, is_held: bool) -> Self {
        Self { is_held, ..self }
    }
}

impl Mover for SlideItem {
    fn placed(&self, bounds: Bounds<Pixels>, window: &mut Window, _: &mut App) -> Point<Pixels> {
        let shift = self
            .slides
            .with_mut(|slides| slides.placed(self.key, bounds.origin, self.is_held));
        if shift.is_some() {
            window.request_animation_frame();
        }
        shift.unwrap_or_default()
    }
}

#[track_caller]
pub fn use_layout_slide(window: &mut Window, cx: &mut App) -> LayoutSlide {
    let slides = use_hook(window, cx, || CopyValue::new(Slides::default()));
    LayoutSlide { slides }
}

use gpui::{App, Bounds, IntoElement, Pixels, Point, ScrollHandle, Window, point, px};
use ndekoui_core::motion::{
    CubicBezier, MeasuredSize, Reveal, ScrollAxis, ScrollOffset, SpringOptions, Target, Transition,
    scrolled_share,
};

use super::carry::{Mover, watch};
use super::course::{Course, mixed};
use super::moving::use_moving_pose;
use super::pose::{Courses, Pose, pixels};
use crate::look::Look;
use crate::state::{CopyValue, Signal, Task, spawn, use_hook, use_signal};
use crate::time::Frames;

const PERCENT: f32 = 100.0;

const DEFAULT_EASE: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const DEFAULT_OFFSET: Transition = Transition::Spring(SpringOptions {
    stiffness: Some(500.0),
    damping: Some(25.0),
    rest_speed: Some(10.0),
    ..SpringOptions::NONE
});

const DEFAULT_SCALE: Transition = Transition::Spring(SpringOptions {
    stiffness: Some(550.0),
    damping: Some(30.0),
    rest_speed: Some(10.0),
    ..SpringOptions::NONE
});

const SCROLL_GLIDE: Transition = Transition::tween(0.35, CubicBezier::new(0.42, 0.0, 0.58, 1.0));

/// Further than this from the last frame of a glide, somebody else has scrolled.
const TAKEN_OVER: f64 = 1.0;

/// A box that scrolls. Its element takes `.track_scroll(&container.handle())`.
#[derive(Clone, Copy, PartialEq)]
pub struct ScrollContainer {
    handle: CopyValue<ScrollHandle>,
    turn: Signal<u64>,
    gliding: CopyValue<Option<Task>>,
    is_reduced: CopyValue<bool>,
}

impl ScrollContainer {
    /// The component that made the box is still drawn.
    pub(crate) fn is_kept(&self) -> bool {
        self.handle.try_peek().is_ok()
    }

    pub fn handle(&self) -> ScrollHandle {
        self.handle.get()
    }

    pub fn scroll_top(&self) -> f64 {
        let offset = self.handle().offset();
        -f64::from(offset.y)
    }

    pub fn scroll_left(&self) -> f64 {
        let offset = self.handle().offset();
        -f64::from(offset.x)
    }

    pub fn scroll_to_top(&self, top: f64) {
        self.stop_glide();
        self.place_at(top);
    }

    /// As a smooth scroll does. A wheel or a finger takes over at once.
    pub fn glide_to_top(&self, top: f64) {
        self.stop_glide();
        if *self.is_reduced.peek() {
            self.place_at(top);
            return;
        }
        let task = spawn(glide(*self, top));
        self.gliding.set(Some(task));
    }

    pub fn glide_to_bottom(&self) {
        self.glide_to_top(self.max_scroll_top());
    }

    fn is_drawn(self) -> bool {
        self.handle().bounds().size.height > pixels(0.0)
    }

    pub fn max_scroll_top(&self) -> f64 {
        let room = self.handle().max_offset().y;
        f64::from(room)
    }

    fn stop_glide(self) {
        let gliding = self.gliding.with_mut(Option::take);
        if let Some(task) = gliding {
            task.cancel();
        }
    }

    fn place_at(self, top: f64) {
        let handle = self.handle();
        let room = f64::from(handle.max_offset().y);
        // Before its first draw the box does not know its room: GPUI cuts what is too far.
        let reached = if self.is_drawn() { top.min(room) } else { top };
        let reached = reached.max(0.0);
        let across = handle.offset().x;
        handle.set_offset(point(across, pixels(-reached)));
        self.turn.with_mut(|turn| *turn += 1);
    }

    /// From 0 at the top to 1 at the bottom.
    pub fn y_progress(&self) -> f64 {
        if !self.is_drawn() {
            return 0.0;
        }
        let room = self.handle().max_offset().y;
        scrolled_share(self.scroll_top(), f64::from(room))
    }

    pub fn x_progress(&self) -> f64 {
        if !self.is_drawn() {
            return 0.0;
        }
        let room = self.handle().max_offset().x;
        scrolled_share(self.scroll_left(), f64::from(room))
    }
}

async fn glide(container: ScrollContainer, top: f64) {
    let from = container.scroll_top();
    let room = container.handle().max_offset().y;
    let to = top.min(f64::from(room)).max(0.0);
    let course = Course::new(&SCROLL_GLIDE);
    let mut frames = Frames::start();
    let mut last = from;
    while let Some(elapsed) = frames.next().await {
        let moved_since = container.scroll_top() - last;
        let is_taken_over = moved_since.abs() > TAKEN_OVER;
        if is_taken_over {
            return;
        }
        let share = course.share(elapsed);
        container.place_at(mixed(from, to, share));
        last = container.scroll_top();
        if course.is_over(elapsed) {
            return;
        }
    }
}

#[track_caller]
pub fn use_scroll_container(window: &mut Window, cx: &mut App) -> ScrollContainer {
    let is_reduced = cx.reduce_motion();
    let container = use_hook(window, cx, || ScrollContainer {
        handle: CopyValue::new(ScrollHandle::new()),
        turn: Signal::new(0),
        gliding: CopyValue::new(None),
        is_reduced: CopyValue::new(is_reduced),
    });
    container.is_reduced.set(is_reduced);
    container
}

/// How far an element is through a scroll box, between two meeting points.
#[derive(Clone, Copy, PartialEq)]
pub struct ScrollThrough {
    container: ScrollContainer,
    offset: ScrollOffset,
    progress: Signal<f64>,
}

impl ScrollThrough {
    pub fn progress(&self) -> f64 {
        self.progress.get()
    }

    pub fn probe(&self) -> impl IntoElement + use<> {
        watch(*self)
    }
}

impl Mover for ScrollThrough {
    fn placed(&self, bounds: Bounds<Pixels>, window: &mut Window, _: &mut App) -> Point<Pixels> {
        let page = window.viewport_size();
        let mut view = self.container.handle().bounds();
        // No box scrolls: the element is seen through the window.
        if !self.container.is_drawn() {
            view.size = page;
        }
        let current = self.container.scroll_top();
        let from_view_top = bounds.top() - view.top();
        let axis = ScrollAxis {
            current,
            container_length: f64::from(view.size.height),
            target_length: f64::from(bounds.size.height),
            target_inset: f64::from(from_view_top) + current,
        };
        let viewport = MeasuredSize {
            width: f64::from(page.width),
            height: f64::from(page.height),
        };
        let progress = axis.progress(self.offset, viewport);
        let is_same = *self.progress.peek() == progress;
        if !is_same {
            self.progress.set(progress);
            window.request_animation_frame();
        }
        Point::default()
    }
}

#[track_caller]
pub fn use_scroll_through(
    window: &mut Window,
    cx: &mut App,
    container: ScrollContainer,
    offset: ScrollOffset,
) -> ScrollThrough {
    let progress = use_signal(window, cx, || 0.0);
    ScrollThrough {
        container,
        offset,
        progress,
    }
}

/// `root` is not told: an element is seen through every box that clips it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct InViewOptions {
    /// As in CSS, in `px` or `%`: `"0px 0px -50px 0px"`.
    pub margin: Option<&'static str>,
    pub amount: f64,
    pub once: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub struct ElementInView {
    is_in_view: Signal<bool>,
    options: InViewOptions,
}

impl ElementInView {
    pub fn is_in_view(&self) -> bool {
        self.is_in_view.get()
    }

    pub fn probe(&self) -> impl IntoElement + use<> {
        watch(*self)
    }

    fn is_seen(self, bounds: Bounds<Pixels>, window: &Window) -> bool {
        let clip = window.content_mask().bounds;
        let view = grown(clip, self.options.margin.unwrap_or_default());
        let is_apart_across = bounds.right() < view.left() || bounds.left() > view.right();
        let is_apart_down = bounds.bottom() < view.top() || bounds.top() > view.bottom();
        if is_apart_across || is_apart_down {
            return false;
        }
        let seen = area_of(bounds.intersect(&view));
        let wanted = area_of(bounds) * self.options.amount;
        seen >= wanted
    }
}

fn area_of(bounds: Bounds<Pixels>) -> f64 {
    let width = f64::from(bounds.size.width);
    let height = f64::from(bounds.size.height);
    width * height
}

fn grown(clip: Bounds<Pixels>, margin: &str) -> Bounds<Pixels> {
    let sides: Vec<&str> = margin.split_whitespace().collect();
    let side_at = |places: [usize; 3]| {
        let side = places.iter().find_map(|place| sides.get(*place));
        side.copied().unwrap_or_default()
    };
    let top = margin_of(side_at([0, 0, 0]), clip.size.height);
    let right = margin_of(side_at([1, 0, 0]), clip.size.width);
    let bottom = margin_of(side_at([2, 0, 0]), clip.size.height);
    let left = margin_of(side_at([3, 1, 0]), clip.size.width);
    Bounds::from_corners(
        point(clip.left() - left, clip.top() - top),
        point(clip.right() + right, clip.bottom() + bottom),
    )
}

fn margin_of(text: &str, length: Pixels) -> Pixels {
    if let Some(percent) = text.strip_suffix('%') {
        let percent = percent.parse::<f32>().unwrap_or_default();
        return length * (percent / PERCENT);
    }
    let amount = text.trim_end_matches("px");
    let amount = amount.parse::<f32>().unwrap_or_default();
    px(amount)
}

impl Mover for ElementInView {
    fn placed(&self, bounds: Bounds<Pixels>, window: &mut Window, _: &mut App) -> Point<Pixels> {
        let was_seen = *self.is_in_view.peek();
        let is_settled = was_seen && self.options.once;
        if is_settled {
            return Point::default();
        }
        let is_seen = self.is_seen(bounds, window);
        if is_seen != was_seen {
            self.is_in_view.set(is_seen);
            window.request_animation_frame();
        }
        Point::default()
    }
}

/// `.child(view.probe())` or `.carried(view)` on the element to watch.
#[track_caller]
pub fn use_in_view_within(
    window: &mut Window,
    cx: &mut App,
    options: InViewOptions,
) -> ElementInView {
    let is_in_view = use_signal(window, cx, || false);
    ElementInView {
        is_in_view,
        options,
    }
}

#[track_caller]
pub fn use_reveal(window: &mut Window, cx: &mut App, reveal: &Reveal, is_visible: bool) -> Look {
    let mut target = reveal.hidden;
    if is_visible {
        target = reveal.visible;
    }
    let fade = reveal.transition.unwrap_or(DEFAULT_EASE);
    let own_fade = target.opacity_transition.unwrap_or(fade);
    let mut place = reveal
        .transition
        .unwrap_or_else(|| default_place_of(&target));
    if reveal.skips_movement {
        place = Transition::Instant;
    }
    let courses = Courses {
        opacity: Course::delayed(&own_fade, reveal.delay),
        filter: Course::delayed(&fade, reveal.delay),
        place: Course::delayed(&place, reveal.delay),
    };
    use_moving_pose(window, cx, Pose::of(&target, None), courses)
}

fn default_place_of(target: &Target) -> Transition {
    let has_offset = target.x.is_some() || target.y.is_some();
    if has_offset {
        return DEFAULT_OFFSET;
    }
    if target.scale.is_some() {
        return DEFAULT_SCALE;
    }
    DEFAULT_EASE
}

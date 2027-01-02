use gpui::{App, Window};
use ndekoui_core::motion::{MeasuredSize, SizeAxis, Target, Transition};

use super::course::{Course, mixed};
use super::pose::{Courses, HEIGHT, Pose, Run, WIDTH};
use crate::look::Look;
use crate::state::{CopyValue, use_hook};
use crate::time::now_ms;

struct Moving {
    target: Pose,
    run: Option<Run>,
}

impl Moving {
    fn pose_at(&self, now: f64) -> Pose {
        self.run.map_or(self.target, |run| run.pose_at(now))
    }

    fn aim(&mut self, target: Pose, courses: Courses, now: f64) {
        if target == self.target {
            return;
        }
        let from = self.pose_at(now);
        self.target = target;
        self.run = Some(Run {
            from,
            to: target,
            courses,
            started_at: now,
        });
    }

    fn settle(&mut self, now: f64) {
        self.run = self.run.filter(|run| !run.is_over(now));
    }
}

/// A look that moves to its target each time the target changes, as an element with a CSS
/// `transition` does. The first target is there at once.
#[track_caller]
pub fn use_moving_look(
    window: &mut Window,
    cx: &mut App,
    target: &Target,
    transition: &Transition,
    delay: f64,
    should_reduce_motion: bool,
) -> Look {
    let mut courses = Courses::of(target, transition, delay);
    if should_reduce_motion {
        courses.place = Course::new(&Transition::Instant);
    }
    use_moving_pose(window, cx, Pose::at_rest(target), courses)
}

#[track_caller]
pub(super) fn use_moving_pose(
    window: &mut Window,
    cx: &mut App,
    target: Pose,
    courses: Courses,
) -> Look {
    let moving = use_hook(window, cx, || CopyValue::new(Moving { target, run: None }));
    let now = now_ms();
    let mut moving = moving.write();
    moving.aim(target, courses, now);
    moving.settle(now);
    if moving.run.is_some() {
        window.request_animation_frame();
    }
    moving.pose_at(now).look()
}

/// The size of a box that follows its content, as `size_style` gives it on the web. The box also
/// hides what overflows; its content takes `.carried(measured)`.
#[track_caller]
pub fn use_size_look(
    window: &mut Window,
    cx: &mut App,
    axis: SizeAxis,
    size: Option<MeasuredSize>,
    transition: &Transition,
) -> Look {
    let mut target = Pose::default();
    if axis.moves_height() {
        target.set(HEIGHT, size.map(|size| size.height));
    }
    if axis.moves_width() {
        target.set(WIDTH, size.map(|size| size.width));
    }
    let courses = Courses::of(&Target::NONE, transition, 0.0);
    use_moving_pose(window, cx, target, courses)
}

struct MovingValue {
    from: f64,
    to: f64,
    run: Option<(Course, f64)>,
}

impl MovingValue {
    fn at(&self, now: f64) -> f64 {
        let Some((course, started_at)) = self.run else {
            return self.to;
        };
        let share = course.share(now - started_at);
        mixed(self.from, self.to, share)
    }
}

/// A number that moves to its target each time the target changes: the width of a bar, the
/// length of a stroke. The delay is in seconds.
#[track_caller]
pub fn use_moving_value(
    window: &mut Window,
    cx: &mut App,
    target: f64,
    transition: &Transition,
    delay: f64,
) -> f64 {
    let kept = use_hook(window, cx, || {
        CopyValue::new(MovingValue {
            from: target,
            to: target,
            run: None,
        })
    });
    let now = now_ms();
    let mut value = kept.write();
    let has_new_target = value.to != target;
    if has_new_target {
        value.from = value.at(now);
        value.to = target;
        value.run = Some((Course::delayed(transition, delay), now));
    }
    value.run = value
        .run
        .filter(|(course, started_at)| !course.is_over(now - started_at));
    if value.run.is_some() {
        window.request_animation_frame();
    }
    value.at(now)
}

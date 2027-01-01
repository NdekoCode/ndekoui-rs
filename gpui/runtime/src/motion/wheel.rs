use gpui::{App, Window};
use ndekoui_core::motion::{DigitWheel, NumberTrend, Transition, WheelMove, wrap_into_strip};

use super::course::{Course, mixed};
use crate::state::{CopyValue, use_hook};
use crate::time::now_ms;

const FIRST_HOME: f64 = 10.0;

struct Rolling {
    wheel: DigitWheel,
    from: f64,
    to: f64,
    run: Option<(Course, f64)>,
}

impl Rolling {
    fn cell_at(&self, now: f64) -> f64 {
        let Some((course, started_at)) = self.run else {
            return self.to;
        };
        let share = course.share(now - started_at);
        mixed(self.from, self.to, share)
    }

    fn follow(&mut self, wheel_move: WheelMove, transition: &Transition, now: f64) {
        let shown = self.cell_at(now);
        match wheel_move {
            WheelMove::Stay => return,
            WheelMove::Place { cell } => {
                self.to = f64::from(cell);
                self.run = None;
                return;
            }
            WheelMove::Slide { cell } => {
                self.from = shown;
                self.to = f64::from(cell);
            }
            WheelMove::Wrap { shift, cell } => {
                self.from = wrap_into_strip(shown + f64::from(shift));
                self.to = f64::from(cell);
            }
        }
        self.run = Some((Course::new(transition), now));
    }

    fn settle(&mut self, now: f64) {
        let is_over = self
            .run
            .is_some_and(|(course, started_at)| course.is_over(now - started_at));
        if !is_over {
            return;
        }
        self.run = None;
        if let Some(home) = self.wheel.settle() {
            self.to = f64::from(home);
        }
    }
}

/// A strip of 30 cells, three times 0 to 9, seen through a window of one cell.
#[derive(Clone, Copy, PartialEq)]
pub struct DigitStrip {
    rolling: CopyValue<Rolling>,
}

impl DigitStrip {
    /// The cell in the window. The strip is drawn that many cell heights above it.
    pub fn cell(&self) -> f64 {
        self.rolling.with(|rolling| rolling.cell_at(now_ms()))
    }
}

/// `transition` is the one of the strip, which the web keeps in its class.
#[track_caller]
pub fn use_digit_wheel(
    window: &mut Window,
    cx: &mut App,
    digit: u8,
    trend: NumberTrend,
    transition: &Transition,
    should_reduce_motion: bool,
) -> DigitStrip {
    let rolling = use_hook(window, cx, || {
        CopyValue::new(Rolling {
            wheel: DigitWheel::new(digit),
            from: FIRST_HOME + f64::from(digit),
            to: FIRST_HOME + f64::from(digit),
            run: None,
        })
    });
    let is_moving = rolling.with_mut(|rolling| {
        let now = now_ms();
        let wheel_move = rolling.wheel.roll(digit, trend, should_reduce_motion);
        rolling.follow(wheel_move, transition, now);
        rolling.settle(now);
        rolling.run.is_some()
    });
    if is_moving {
        window.request_animation_frame();
    }
    DigitStrip { rolling }
}

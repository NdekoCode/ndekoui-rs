use ndekoui_core::motion::{Glide, SpringSample, Transition};

const WHOLE: f64 = 100.0;
const MS_PER_SECOND: f64 = 1000.0;

/// How far along a transition is: what a CSS timing function is on the web.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Course {
    glide: Glide,
    delay_ms: f64,
    milliseconds: f64,
}

impl Course {
    pub fn new(transition: &Transition) -> Self {
        Self::delayed(transition, 0.0)
    }

    /// The delay is in seconds, as in a `PresenceMotion`.
    pub fn delayed(transition: &Transition, delay: f64) -> Self {
        let glide = Glide::new(transition, 0.0, WHOLE, 0.0);
        let delay_ms = delay * MS_PER_SECOND;
        let moving_ms = transition.milliseconds();
        let total_ms = moving_ms + delay_ms;
        Self {
            glide,
            delay_ms,
            milliseconds: total_ms.max(0.0),
        }
    }

    /// The length of the move with its delay.
    pub fn milliseconds(&self) -> f64 {
        self.milliseconds
    }

    /// The part of the move done after `elapsed_ms`: 0 at the start, 1 at the end, past 1 when a
    /// spring overshoots.
    pub fn share(&self, elapsed_ms: f64) -> f64 {
        if self.is_over(elapsed_ms) {
            return 1.0;
        }
        let moving_ms = elapsed_ms - self.delay_ms;
        let is_waiting = moving_ms < 0.0;
        if is_waiting {
            return 0.0;
        }
        let SpringSample { value, .. } = self.glide.sample(moving_ms);
        value / WHOLE
    }

    pub fn is_over(&self, elapsed_ms: f64) -> bool {
        elapsed_ms >= self.milliseconds
    }
}

pub(super) fn mixed(from: f64, to: f64, share: f64) -> f64 {
    let span = to - from;
    from + span * share
}

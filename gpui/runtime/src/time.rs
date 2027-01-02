use std::time::Duration;

use futures_channel::oneshot;
use gpui::AnyWindowHandle;
use jiff::Timestamp;
use jiff::tz::TimeZone;

use crate::state::runtime;

const SHORTEST_WAIT_MS: u64 = 1;

/// Whole milliseconds since 1970.
pub fn now_ms() -> f64 {
    let now = Timestamp::now();
    now.as_millisecond() as f64
}

/// How far the local clock is ahead of UTC at that moment.
pub fn local_offset_ms(at_ms: f64) -> f64 {
    let whole_ms = at_ms.floor() as i64;
    let Ok(moment) = Timestamp::from_millisecond(whole_ms) else {
        return 0.0;
    };
    let offset = TimeZone::system().to_offset(moment);
    let seconds_ahead = offset.seconds();
    f64::from(seconds_ahead) * 1000.0
}

pub async fn wait_ms(delay_ms: u64) {
    let delay_ms = delay_ms.max(SHORTEST_WAIT_MS);
    let delay = Duration::from_millis(delay_ms);
    runtime::wait(delay).await;
}

/// A regular beat, which does not drift when the work between two beats takes time.
pub struct Ticker {
    delay_ms: f64,
    next_at_ms: f64,
}

impl Ticker {
    pub fn every_ms(delay_ms: u64) -> Self {
        let delay_ms = delay_ms.max(SHORTEST_WAIT_MS) as f64;
        Self {
            delay_ms,
            next_at_ms: now_ms() + delay_ms,
        }
    }

    pub async fn next(&mut self) -> bool {
        let left = self.next_at_ms - now_ms();
        let left = left.max(0.0);
        wait_ms(left as u64).await;
        let planned = self.next_at_ms + self.delay_ms;
        self.next_at_ms = planned.max(now_ms());
        true
    }
}

/// The frames of the window, each with the milliseconds since the start.
pub struct Frames {
    window: Option<AnyWindowHandle>,
    started_at_ms: f64,
}

impl Frames {
    pub fn start() -> Self {
        Self {
            window: runtime::current_window(),
            started_at_ms: now_ms(),
        }
    }

    /// `None` once the window is closed.
    pub async fn next(&mut self) -> Option<f64> {
        let window = self.window?;
        let (sender, frame) = oneshot::channel::<()>();
        let mut app = runtime::app();
        let asked = window.update(&mut app, |_, window, _| {
            window.on_next_frame(move |_, _| {
                let _ = sender.send(());
            });
        });
        asked.ok()?;
        frame.await.ok()?;
        let elapsed = now_ms() - self.started_at_ms;
        Some(elapsed)
    }
}

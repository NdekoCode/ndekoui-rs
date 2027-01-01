//! Time spent moving, and the box of an element. A frame is asked for only while something moves.

use gpui::prelude::*;
use gpui::{App, Bounds, Pixels, Window};

use crate::motion::{ScrollBoost, ScrollContainer, use_scroll_container, wrap};
use crate::probe::probe;
use crate::state::{CopyValue, try_use_context, use_hook};
use crate::time::now_ms;

const MS_PER_SECOND: f64 = 1000.0;

#[derive(Clone, Copy, Default)]
struct RunningTime {
    elapsed: f64,
    last_at: Option<f64>,
}

/// Milliseconds spent running. The count holds while `is_running` is false.
#[track_caller]
pub fn use_running_time(window: &mut Window, cx: &mut App, is_running: bool) -> f64 {
    let kept = use_hook(window, cx, || CopyValue::new(RunningTime::default()));
    let mut time = kept.get();
    if !is_running {
        time.last_at = None;
        kept.set(time);
        return time.elapsed;
    }
    let now = now_ms();
    if let Some(last_at) = time.last_at {
        time.elapsed += now - last_at;
    }
    time.last_at = Some(now);
    kept.set(time);
    window.request_animation_frame();
    time.elapsed
}

/// The box of an element, in window pixels, as it was last drawn.
#[derive(Clone, Copy, PartialEq)]
pub struct BoxProbe {
    drawn: CopyValue<Option<Bounds<Pixels>>>,
}

impl BoxProbe {
    pub fn get(&self) -> Option<Bounds<Pixels>> {
        *self.drawn.peek()
    }

    /// The absolute child that reports the box of its parent. The parent is `relative`.
    pub fn probe(&self) -> impl IntoElement + use<> {
        let drawn = self.drawn;
        probe(move |bounds, window, _| {
            let has_changed = *drawn.peek() != Some(bounds);
            if has_changed {
                drawn.set(Some(bounds));
                window.request_animation_frame();
            }
        })
    }
}

#[track_caller]
pub fn use_box(window: &mut Window, cx: &mut App) -> BoxProbe {
    let drawn = use_hook(window, cx, || CopyValue::new(None));
    BoxProbe { drawn }
}

/// The scroll box a piece follows: the given one, or the one of its page. A page that scrolls hands its own
/// with `provide(container, ..)`, as the web has `document.scrollingElement`.
#[track_caller]
pub fn use_page_scroll(
    window: &mut Window,
    cx: &mut App,
    given: Option<ScrollContainer>,
) -> ScrollContainer {
    let own = use_scroll_container(window, cx);
    let page = try_use_context::<ScrollContainer>(window, cx);
    given.or(page).unwrap_or(own)
}

/// A line of text that runs on its own, and faster while the page scrolls.
#[derive(Clone, Copy)]
pub struct ScrollRunPlan {
    pub container: ScrollContainer,
    /// Pixels in a second when nothing scrolls.
    pub speed: f64,
    /// -1 to the left, 1 to the right.
    pub sign: f64,
    /// Scrolling up turns the run around.
    pub reverses: bool,
    pub is_running: bool,
    /// The length of one copy: the run starts again after it.
    pub length: f64,
}

#[derive(Clone, Copy)]
struct ScrollRun {
    sign: f64,
    offset: f64,
    elapsed: f64,
    boost: ScrollBoost,
}

impl ScrollRunPlan {
    fn sign_for(&self, boost: f64, last_sign: f64) -> f64 {
        if !self.reverses {
            return self.sign;
        }
        if boost < 0.0 {
            return -self.sign;
        }
        if boost > 0.0 {
            return self.sign;
        }
        last_sign
    }
}

/// Where the first copy is drawn, from minus one length to 0.
#[track_caller]
pub fn use_scroll_run(window: &mut Window, cx: &mut App, plan: ScrollRunPlan) -> f64 {
    let elapsed = use_running_time(window, cx, plan.is_running);
    let kept = use_hook(window, cx, || {
        CopyValue::new(ScrollRun {
            sign: plan.sign,
            offset: 0.0,
            elapsed: 0.0,
            boost: ScrollBoost::default(),
        })
    });
    let mut run = kept.get();
    let seconds = (elapsed - run.elapsed) / MS_PER_SECOND;
    run.elapsed = elapsed;
    if plan.is_running {
        let boost = run.boost.advance(plan.container.scroll_top(), now_ms());
        run.sign = plan.sign_for(boost, run.sign);
        let distance_at_rest = plan.speed * seconds;
        run.offset += run.sign * distance_at_rest * (1.0 + boost.abs());
    }
    let is_measured = plan.length > 0.0;
    if is_measured {
        run.offset = wrap(-plan.length, 0.0, run.offset);
    }
    kept.set(run);
    if !is_measured {
        return 0.0;
    }
    run.offset
}

use dioxus::core::Task;
use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::time::wait_ms;

use super::level::follow_level;
use super::ring_geometry::RingSpec;
use super::ring_loops::ring_script_of;
use super::ring_pace::{POLL_MS, POLL_S, START_LEVEL, heard_level_of, pace_of, rate_of};
use super::use_play_while_seen::PlayWhileSeen;

/// What tells the script the ring goes away.
const CLOSE: &str = "close";

/// What the script was last told.
#[derive(Clone, Copy, Default, PartialEq)]
struct Told {
    is_still: bool,
    can_loop: bool,
    is_live: bool,
}

fn flag_of(is_on: bool) -> f64 {
    if is_on {
        return 1.0;
    }
    0.0
}

fn stop(mut task: CopyValue<Option<Task>>) {
    let running = task.take();
    if let Some(running) = running {
        running.cancel();
    }
}

/// While the ring is seen, reads the level a few times a second and
/// retimes the lap.
async fn retime(script: Eval) {
    let mut followed = START_LEVEL;
    let mut elapsed = 0.0;
    let poll = POLL_MS as f64;
    loop {
        wait_ms(POLL_MS).await;
        elapsed += poll;
        let heard = heard_level_of(elapsed);
        followed = follow_level(followed, heard, POLL_S);
        let pace = pace_of(followed);
        let rate = rate_of(pace);
        let paced = f64::from(pace);
        let _ = script.send(("pace", paced, rate));
    }
}

/// Tells the script what changed since it was last told, in the order
/// the ring's effects run: reduced motion, then the laps, then whether
/// they play.
fn tell(script: Eval, told: Told, now: Told) {
    if told.is_still != now.is_still {
        let _ = script.send(("still", flag_of(now.is_still)));
    }
    if told.can_loop != now.can_loop {
        let _ = script.send(("loop", flag_of(now.can_loop)));
    }
    if told.is_live != now.is_live {
        let _ = script.send(("live", flag_of(now.is_live)));
    }
}

/// The animations of a ring are made when it becomes active and paused
/// whenever it is not seen, so they ask for no frame off screen or in a
/// hidden tab. While it is seen a timer reads the level a few times a
/// second and retimes the lap. When the ring goes quiet each bar glides
/// back to rest and the animations are gone. Under reduced motion none are
/// made. Call it on every render.
pub fn use_ring_motion(seen: PlayWhileSeen, spec: RingSpec, is_active: bool) {
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    let told = use_hook(|| CopyValue::new(Told::default()));
    let timer = use_hook(|| CopyValue::new(None::<Task>));
    use_drop(move || {
        stop(timer);
        let running = *script.peek();
        if let Some(running) = running {
            let _ = running.send(CLOSE);
        }
    });
    let can_loop = is_active && !seen.is_still;
    let is_live = can_loop && seen.is_on_screen;
    let now = Told {
        is_still: seen.is_still,
        can_loop,
        is_live,
    };
    let has_mounted = seen.mark().is_some();
    let is_started = script.peek().is_some();
    if has_mounted && !is_started {
        let source = ring_script_of(&seen.selector(), spec);
        let started = document::eval(&source);
        let mut kept = script;
        kept.set(Some(started));
    }
    let running = *script.peek();
    let Some(running) = running else {
        return;
    };
    let last = *told.peek();
    if last == now {
        return;
    }
    tell(running, last, now);
    let mut kept = told;
    kept.set(now);
    if last.is_live == now.is_live {
        return;
    }
    stop(timer);
    if !now.is_live {
        return;
    }
    let task = spawn(retime(running));
    let mut kept_timer = timer;
    kept_timer.set(Some(task));
}

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use leptos::html::Span;
use leptos::prelude::*;
use leptos::web_sys::Element;

use super::level::follow_level;
use super::ring_geometry::RingSpec;
use super::ring_loops::{
    RingLoops, cancel_all, land_all, pause_all, play_all, set_lap_pace, start_ring_loops,
};
use super::ring_pace::{POLL_MS, POLL_S, START_LEVEL, heard_level_of, pace_of};

type SharedLoops = Rc<RefCell<RingLoops>>;

fn now_of() -> f64 {
    let performance = window().performance();
    performance.map(|clock| clock.now()).unwrap_or_default()
}

/// The laps of one active ring, from the moment they start until the ring
/// goes quiet: dropping it lands them.
struct RingRun {
    root: Element,
    loops: SharedLoops,
    running: StoredValue<Option<SharedLoops>, LocalStorage>,
    is_still: Signal<bool>,
}

impl Drop for RingRun {
    /// Stopped by the reduced motion setting, a ring goes straight to rest
    /// instead of gliding there.
    fn drop(&mut self) {
        self.running.try_set_value(None);
        let animations = self.loops.borrow().animations.clone();
        let is_still = self.is_still.try_get_untracked().unwrap_or(true);
        let is_connected = self.root.is_connected();
        let can_glide = is_connected && !is_still;
        if can_glide {
            land_all(&animations);
            return;
        }
        cancel_all(&animations);
    }
}

fn retime(
    running: StoredValue<Option<SharedLoops>, LocalStorage>,
    started_at: f64,
    followed: &Cell<f64>,
) {
    let loops = running.try_with_value(Clone::clone).flatten();
    let Some(loops) = loops else {
        return;
    };
    let now = now_of();
    let elapsed = now - started_at;
    let heard = heard_level_of(elapsed);
    let next = follow_level(followed.get(), heard, POLL_S);
    followed.set(next);
    let pace = pace_of(next);
    set_lap_pace(&mut loops.borrow_mut(), pace);
}

/// The animations of a ring are made when it becomes active and paused
/// whenever it is not seen, so they ask for no frame off screen or in a
/// hidden tab. While it is seen a timer reads the level a few times a
/// second and retimes the lap. When the ring goes quiet each bar glides
/// back to rest and the animations are gone. Under reduced motion none are
/// made.
pub fn use_ring_motion(
    root: NodeRef<Span>,
    spec: RingSpec,
    is_active: Signal<bool>,
    is_still: Signal<bool>,
    is_on_screen: Signal<bool>,
) {
    let running = StoredValue::new_local(None::<SharedLoops>);
    let can_loop = Signal::derive(move || {
        let active = is_active.get();
        let still = is_still.get();
        active && !still
    });
    let is_live = Signal::derive(move || {
        let loops = can_loop.get();
        let on_screen = is_on_screen.get();
        loops && on_screen
    });
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(span) = root.get() else {
            return;
        };
        if !can_loop.get() {
            return;
        }
        let element = Element::from(span);
        let started = start_ring_loops(&element, spec);
        pause_all(&started.animations);
        let loops = Rc::new(RefCell::new(started));
        running.set_value(Some(loops.clone()));
        let playing = loops.clone();
        // Owned by this run of the effect, so both go away with it.
        Effect::new(move |_| {
            let live = is_live.get();
            let animations = playing.borrow().animations.clone();
            if live {
                play_all(&animations);
                return;
            }
            pause_all(&animations);
        });
        let run = RingRun {
            root: element,
            loops,
            running,
            is_still,
        };
        StoredValue::new_local(run);
    });
    Effect::new(move |_| {
        if !is_live.get() {
            return;
        }
        let started_at = now_of();
        let followed = Rc::new(Cell::new(START_LEVEL));
        let tick = move || retime(running, started_at, &followed);
        let period = Duration::from_millis(POLL_MS);
        let timer = set_interval_with_handle(tick, period);
        let Ok(timer) = timer else {
            return;
        };
        on_cleanup(move || timer.clear());
    });
}

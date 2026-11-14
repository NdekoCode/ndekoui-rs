//! The `Presence` part for Dioxus: one element that a condition shows and
//! hides, entering and leaving with a presence, as motion's
//! `AnimatePresence initial={false}` plays a `motion` element.
//!
//! ```ignore
//! let reduce = use_prefers_reduced_motion();
//! let presence = use_presence(is_open, row_presence_of(reduce()));
//! rsx! {
//!     if presence.is_mounted() {
//!         li {
//!             class: "overflow-hidden",
//!             style: presence.style(),
//!             onmounted: move |event| presence.on_mounted(event),
//!             "Row"
//!         }
//!     }
//! }
//! ```
//!
//! The element waits for each transition with a timer of its length. A look
//! that sets `height: auto` measures `scrollHeight`, which leaves out the
//! border: draw a border on a child of the moving element.

use std::rc::Rc;

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_core::motion::{
    PresenceMotion, PresencePhase, PresenceReading, PresenceState, PresenceStep,
};

/// The task that takes the element's next step, with the state it was
/// started in.
type RunningStep = Option<(PresenceState, Task)>;

/// The element a presence moves, once it has mounted.
type MountedElement = Option<Rc<MountedData>>;

/// A presence played on one element.
#[derive(Clone, Copy)]
pub struct Presence {
    state: Signal<PresenceState>,
    motion: PresenceMotion,
    element: Signal<MountedElement>,
}

impl Presence {
    /// Whether the element is in the page: while it is shown, and while it
    /// leaves. Draw the element under an `if` that reads it.
    pub fn is_mounted(&self) -> bool {
        let state = *self.state.read();
        state.is_mounted()
    }

    /// The element's inline style: its look, with the transition that moves
    /// it while it enters or leaves.
    pub fn style(&self) -> String {
        let state = *self.state.read();
        self.motion.style(&state)
    }

    /// Give it the element's `onmounted` event.
    pub fn on_mounted(&self, event: MountedEvent) {
        let data = event.data();
        let mut element = self.element;
        element.set(Some(data));
    }
}

/// Plays `motion` on the element `is_shown` shows. Shown, it enters from its
/// `initial` look; hidden, it leaves to its `exit` look and stays in the
/// page until it has left. An element shown on the first render starts at
/// rest, as with `initial={false}`, so the server render and the hydration
/// agree.
pub fn use_presence(is_shown: bool, motion: PresenceMotion) -> Presence {
    let state = use_signal(|| PresenceState::first(is_shown));
    let element = use_signal(|| None);
    let mut latest_motion = use_hook(|| CopyValue::new(motion));
    latest_motion.set(motion);
    let running = use_hook(|| CopyValue::new(None));

    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&is_shown,), move |(is_shown,)| {
        follow_shown(is_shown, latest_motion, state, element);
    });
    use_effect(follow);
    use_effect(move || drive(state, latest_motion, element, running));

    Presence {
        state,
        motion,
        element,
    }
}

/// Moves the state when the element is shown or hidden.
fn follow_shown(
    is_shown: bool,
    motion: CopyValue<PresenceMotion>,
    state: Signal<PresenceState>,
    element: Signal<MountedElement>,
) {
    let current = *state.peek();
    let motion = *motion.peek();
    let next = current.toggled(is_shown, &motion);
    let has_changed = next != current;
    if has_changed {
        change_state(state, element, next);
    }
}

/// Moves the element to `next`. An element that has left the page is
/// forgotten at once, so a reading for the next one waits until it mounts.
fn change_state(
    mut state: Signal<PresenceState>,
    mut element: Signal<MountedElement>,
    next: PresenceState,
) {
    state.set(next);
    let has_left = next.phase == PresencePhase::Absent;
    if has_left {
        element.set(None);
    }
}

/// Starts the step the state asks for: a reading of the element, or a wait
/// for its transition to end. Effects run once the page has the render, so
/// each reading sees the look of the state that asked for it.
fn drive(
    state: Signal<PresenceState>,
    motion: CopyValue<PresenceMotion>,
    element: Signal<MountedElement>,
    mut running: CopyValue<RunningStep>,
) {
    let current = state();
    let mounted = element();
    let is_running = is_running_in(&running.peek(), current);
    if is_running {
        return;
    }
    stop(running);
    let motion = *motion.peek();
    let step = current.step(&motion);
    let task = match step {
        PresenceStep::Rest => return,
        PresenceStep::Read(reading) => {
            let Some(mounted) = mounted else {
                // Not mounted yet: the mounting runs the step again.
                return;
            };
            spawn(take_reading(current, reading, mounted, state))
        }
        PresenceStep::Wait(milliseconds) => spawn(wait(current, milliseconds, state, element)),
    };
    running.set(Some((current, task)));
}

fn is_running_in(running: &RunningStep, current: PresenceState) -> bool {
    let Some((started_in, _)) = running else {
        return false;
    };
    *started_in == current
}

fn stop(mut running: CopyValue<RunningStep>) {
    let started = *running.peek();
    running.set(None);
    if let Some((_, task)) = started {
        task.cancel();
    }
}

/// Reads the element, then moves the state on, unless it has changed in
/// the meantime.
async fn take_reading(
    current: PresenceState,
    reading: PresenceReading,
    mounted: Rc<MountedData>,
    mut state: Signal<PresenceState>,
) {
    let value = measure(&mounted, reading).await;
    let is_stale = *state.peek() != current;
    if is_stale {
        return;
    }
    let next = moved_on(current, value);
    state.set(next);
}

/// The reading, in pixels, when the renderer can give it.
async fn measure(mounted: &MountedData, reading: PresenceReading) -> Option<f64> {
    match reading {
        PresenceReading::ContentHeight => {
            let size = mounted.get_scroll_size().await;
            let size = size.ok()?;
            Some(size.height)
        }
        PresenceReading::Height => {
            let rect = mounted.get_client_rect().await;
            let rect = rect.ok()?;
            Some(rect.height())
        }
    }
}

fn moved_on(current: PresenceState, value: Option<f64>) -> PresenceState {
    let Some(value) = value else {
        return current.unmeasured();
    };
    current.measured(value)
}

/// Settles the state once the transition has played. A script keeps the
/// time, since Dioxus desktop and mobile run Rust outside the webview; a
/// renderer without scripts settles at once.
async fn wait(
    current: PresenceState,
    milliseconds: f64,
    state: Signal<PresenceState>,
    element: Signal<MountedElement>,
) {
    let script = format!(
        "await new Promise((resolve) => setTimeout(resolve, {milliseconds})); return true;"
    );
    let timer = document::eval(&script);
    let _ = timer.join::<bool>().await;
    let is_stale = *state.peek() != current;
    if is_stale {
        return;
    }
    let next = current.settled();
    change_state(state, element, next);
}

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
//!
//! In a keyed list, `use_presence_list` hands each row a `PresenceRow`, and
//! the row's component plays it with `use_row_presence`, drawing its element
//! without an `if`: the list keeps the row until it has left. A row of a list
//! that pops its leaving rows writes `"data-ndekoui-pop": presence.pop_id()`
//! on its element, so the list finds it in the page.

use std::rc::Rc;

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_core::motion::{
    PresenceMotion, PresencePhase, PresenceReading, PresenceState, PresenceStep,
};

use super::pop::PopMark;

/// The task that takes the element's next step, with the state it was
/// started in.
type RunningStep = Option<(PresenceState, Task)>;

/// The element a presence moves, once it has mounted.
type MountedElement = Option<Rc<MountedData>>;

/// What a row calls once it has left, so its list can drop it.
pub(super) type OnLeft = Rc<dyn Fn()>;

/// What a row of a keyed list gives its presence: pass it to the row's
/// component, which hands it to `use_row_presence`. `use_presence_list`
/// makes it.
#[derive(Clone)]
pub struct PresenceRow {
    pub(super) is_present: bool,
    pub(super) starts_at_rest: bool,
    pub(super) on_left: OnLeft,
    /// Set for a row of a list that pops its leaving rows.
    pub(super) mark: Option<PopMark>,
}

/// Two rows match when their presences do: a key keeps the same list, so
/// what it calls once it has left does not change.
impl PartialEq for PresenceRow {
    fn eq(&self, other: &Self) -> bool {
        let same_presence = self.is_present == other.is_present;
        let same_start = self.starts_at_rest == other.starts_at_rest;
        let same_mark = self.mark == other.mark;
        same_presence && same_start && same_mark
    }
}

/// A presence played on one element.
#[derive(Clone, Copy)]
pub struct Presence {
    state: Signal<PresenceState>,
    motion: PresenceMotion,
    element: Signal<MountedElement>,
    /// The motion of the last render, for the effects and tasks.
    latest_motion: CopyValue<PresenceMotion>,
    running: CopyValue<RunningStep>,
    /// Set for a row of a keyed list.
    row: CopyValue<Option<OnLeft>>,
    /// Set for a row of a list that pops its leaving rows.
    mark: Option<PopMark>,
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

    /// The value of the element's `data-ndekoui-pop` attribute, for a row of
    /// a list that pops its leaving rows: write
    /// `"data-ndekoui-pop": presence.pop_id()`. It comes once the element
    /// has mounted, so the server render matches React's.
    pub fn pop_id(&self) -> Option<String> {
        let mark = self.mark?;
        let is_mounted = self.element.read().is_some();
        if !is_mounted {
            return None;
        }
        let value = mark.value();
        Some(value)
    }

    /// Give it the element's `onmounted` event.
    pub fn on_mounted(&self, event: MountedEvent) {
        let data = event.data();
        let mut element = self.element;
        element.set(Some(data));
    }

    /// Moves the state when the element is shown or hidden.
    fn follow_shown(self, is_shown: bool) {
        let current = *self.state.peek();
        let motion = *self.latest_motion.peek();
        let toggled = current.toggled(is_shown, &motion);
        let next = self.kept(toggled);
        let has_changed = next != current;
        if has_changed {
            self.change_state(next);
        }
    }

    /// A row of a list stays in the page once it has left, until the list
    /// drops it.
    fn kept(self, next: PresenceState) -> PresenceState {
        let is_row = self.row.with_peek(Option::is_some);
        if is_row {
            return next.in_list();
        }
        next
    }

    /// Moves the element to `next`. An element that has gone out of the
    /// page is forgotten at once, so a reading for the next one waits until
    /// it mounts. A row that has left tells its list.
    fn change_state(self, next: PresenceState) {
        let mut state = self.state;
        state.set(next);
        let has_gone = next.phase == PresencePhase::Absent;
        if has_gone {
            let mut element = self.element;
            element.set(None);
        }
        let has_left = next.phase == PresencePhase::Left;
        if has_left {
            self.tell_left();
        }
    }

    fn tell_left(self) {
        let on_left = self.row.with_peek(Option::clone);
        if let Some(on_left) = on_left {
            on_left();
        }
    }

    /// Starts the step the state asks for: a reading of the element, or a
    /// wait for its transition to end. Effects run once the page has the
    /// render, so each reading sees the look of the state that asked for
    /// it.
    fn drive(self) {
        let current = (self.state)();
        let mounted = (self.element)();
        let is_running = is_running_in(&self.running.peek(), current);
        if is_running {
            return;
        }
        self.stop();
        let motion = *self.latest_motion.peek();
        let step = current.step(&motion);
        let task = match step {
            PresenceStep::Rest => return,
            PresenceStep::Read(reading) => {
                let Some(mounted) = mounted else {
                    // Not mounted yet: the mounting runs the step again.
                    return;
                };
                spawn(self.take_reading(current, reading, mounted))
            }
            PresenceStep::Wait(milliseconds) => spawn(self.wait(current, milliseconds)),
        };
        let mut running = self.running;
        running.set(Some((current, task)));
    }

    fn stop(self) {
        let mut running = self.running;
        let started = *running.peek();
        running.set(None);
        if let Some((_, task)) = started {
            task.cancel();
        }
    }

    /// Reads the element, then moves the state on, unless it has changed
    /// in the meantime.
    async fn take_reading(
        self,
        current: PresenceState,
        reading: PresenceReading,
        mounted: Rc<MountedData>,
    ) {
        let value = measure(&mounted, reading).await;
        let is_stale = *self.state.peek() != current;
        if is_stale {
            return;
        }
        let next = moved_on(current, value);
        let mut state = self.state;
        state.set(next);
    }

    /// Settles the state once the transition has played. A script keeps
    /// the time, since Dioxus desktop and mobile run Rust outside the
    /// webview; a renderer without scripts settles at once.
    async fn wait(self, current: PresenceState, milliseconds: f64) {
        let script = format!(
            "await new Promise((resolve) => setTimeout(resolve, {milliseconds})); return true;"
        );
        let timer = document::eval(&script);
        let _ = timer.join::<bool>().await;
        let is_stale = *self.state.peek() != current;
        if is_stale {
            return;
        }
        let settled = current.settled();
        let next = self.kept(settled);
        self.change_state(next);
    }
}

/// Plays `motion` on the element `is_shown` shows. Shown, it enters from its
/// `initial` look; hidden, it leaves to its `exit` look and stays in the
/// page until it has left. An element shown on the first render starts at
/// rest, as with `initial={false}`, so the server render and the hydration
/// agree.
pub fn use_presence(is_shown: bool, motion: PresenceMotion) -> Presence {
    let first = PresenceState::first(is_shown);
    use_started(is_shown, motion, first, None, None)
}

/// Plays `motion` on the element of a row of a keyed list, from the
/// `PresenceRow` the list gave the row. A row of the list's first render
/// starts at rest; a row added later enters from its `initial` look. When
/// its key goes, it leaves to its `exit` look and stays there until the
/// list drops every row that has left.
pub fn use_row_presence(row: PresenceRow, motion: PresenceMotion) -> Presence {
    let PresenceRow {
        is_present,
        starts_at_rest,
        on_left,
        mark,
    } = row;
    let first = PresenceState::first_in_list(starts_at_rest);
    use_started(is_present, motion, first, Some(on_left), mark)
}

/// Starts a presence at `first`, following `is_shown`. Its hooks run in the
/// same order on every render.
fn use_started(
    is_shown: bool,
    motion: PresenceMotion,
    first: PresenceState,
    on_left: Option<OnLeft>,
    mark: Option<PopMark>,
) -> Presence {
    let state = use_signal(|| first);
    let element = use_signal(|| None);
    let mut latest_motion = use_hook(|| CopyValue::new(motion));
    latest_motion.set(motion);
    let running = use_hook(|| CopyValue::new(None));
    let mut row = use_hook(|| CopyValue::new(None));
    row.set(on_left);
    let presence = Presence {
        state,
        motion,
        element,
        latest_motion,
        running,
        row,
        mark,
    };

    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&is_shown,), move |(is_shown,)| {
        presence.follow_shown(is_shown);
    });
    use_effect(follow);
    use_effect(move || presence.drive());
    presence
}

fn is_running_in(running: &RunningStep, current: PresenceState) -> bool {
    let Some((started_in, _)) = running else {
        return false;
    };
    *started_in == current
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

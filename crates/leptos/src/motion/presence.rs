//! The `Presence` part for Leptos: one element that a condition shows and
//! hides, entering and leaving with a presence, as motion's
//! `AnimatePresence initial={false}` plays a `motion` element.
//!
//! ```ignore
//! let reduce = use_prefers_reduced_motion();
//! let motion = Signal::derive(move || row_presence_of(reduce.get()));
//! let presence = use_presence(is_open, motion);
//! view! {
//!     <Show when=move || presence.is_mounted()>
//!         <li
//!             class="overflow-hidden"
//!             style=move || presence.style()
//!             node_ref=presence.node()
//!         >
//!             "Row"
//!         </li>
//!     </Show>
//! }
//! ```
//!
//! The element waits for each transition with a timer of its length. A look
//! that sets `height: auto` measures `scrollHeight`, which leaves out the
//! border: draw a border on a child of the moving element.

use std::time::Duration;

use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use ndekoui_core::motion::{
    PresenceMotion, PresencePhase, PresenceReading, PresenceState, PresenceStep,
};
use web_sys::Element;

const MILLISECONDS_PER_SECOND: f64 = 1000.0;
const STYLE: &str = "style";

/// The timer of the transition an element waits for, with the state it
/// was started in.
type RunningTimer = Option<(PresenceState, TimeoutHandle)>;

/// The element a presence moves, whatever its tag: give it to the
/// element's `node_ref`.
#[derive(Clone, Copy)]
pub struct PresenceNode(RwSignal<Option<Element>, LocalStorage>);

impl<E: ElementType> NodeRefContainer<E> for PresenceNode {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        self.0.set(Some(loaded));
    }
}

/// A presence played on one element.
#[derive(Clone, Copy)]
pub struct Presence {
    state: RwSignal<PresenceState>,
    motion: Signal<PresenceMotion>,
    node: PresenceNode,
    timer: StoredValue<RunningTimer>,
}

impl Presence {
    /// Whether the element is in the page: while it is shown, and while it
    /// leaves. Draw the element under a `Show` that reads it.
    pub fn is_mounted(&self) -> bool {
        let state = self.state.get();
        state.is_mounted()
    }

    /// The element's inline style: its look, with the transition that moves
    /// it while it enters or leaves.
    pub fn style(&self) -> String {
        let state = self.state.get();
        let motion = self.motion.get();
        motion.style(&state)
    }

    /// The element's `node_ref`.
    pub fn node(&self) -> PresenceNode {
        self.node
    }

    /// Moves the state when the element is shown or hidden.
    fn follow_shown(self, is_shown: Signal<bool>) {
        let shown = is_shown.get();
        let current = self.state.get_untracked();
        let motion = self.motion.get_untracked();
        let next = current.toggled(shown, &motion);
        let has_changed = next != current;
        if has_changed {
            self.change_state(next);
        }
    }

    /// Moves the element to `next`. An element that has left the page is
    /// forgotten at once, so a reading for the next one waits until it
    /// loads.
    fn change_state(self, next: PresenceState) {
        self.state.set(next);
        let has_left = next.phase == PresencePhase::Absent;
        if has_left {
            self.node.0.set(None);
        }
    }

    /// Takes the step the state asks for: reads the element at once, or
    /// waits for its transition to end.
    fn drive(self) {
        let current = self.state.get();
        let element = self.node.0.get();
        let is_waiting = self
            .timer
            .with_value(|running| is_waiting_in(running, current));
        if is_waiting {
            return;
        }
        self.stop();
        let motion = self.motion.get_untracked();
        let step = current.step(&motion);
        match step {
            PresenceStep::Rest => {}
            PresenceStep::Read(_) => self.read_through(current, &motion, element),
            PresenceStep::Wait(milliseconds) => self.wait(current, milliseconds),
        }
    }

    /// Takes each reading the state asks for. Before the next reading, the
    /// element gets the style of its new state, so the browser computes
    /// that look and the move to the following one starts from it.
    fn read_through(
        self,
        current: PresenceState,
        motion: &PresenceMotion,
        element: Option<Element>,
    ) {
        let Some(element) = element else {
            // Not loaded yet: the loading runs the step again.
            return;
        };
        let mut next = current;
        while let PresenceStep::Read(reading) = next.step(motion) {
            let value = read(&element, reading);
            next = next.measured(value);
            let style = motion.style(&next);
            let _ = element.set_attribute(STYLE, &style);
        }
        self.state.set(next);
    }

    /// Settles the state once the transition has played.
    fn wait(self, current: PresenceState, milliseconds: f64) {
        let seconds = milliseconds / MILLISECONDS_PER_SECOND;
        let duration = Duration::try_from_secs_f64(seconds);
        let duration = duration.unwrap_or(Duration::ZERO);
        let started = set_timeout_with_handle(move || self.settle(), duration);
        match started {
            Ok(handle) => self.timer.set_value(Some((current, handle))),
            Err(_) => self.settle(),
        }
    }

    fn settle(self) {
        self.timer.set_value(None);
        let current = self.state.get_untracked();
        let next = current.settled();
        self.change_state(next);
    }

    fn stop(self) {
        let running = self.timer.get_value();
        self.timer.set_value(None);
        if let Some((_, handle)) = running {
            handle.clear();
        }
    }
}

/// Plays `motion` on the element `is_shown` shows. Shown, it enters from its
/// `initial` look; hidden, it leaves to its `exit` look and stays in the
/// page until it has left. An element shown on the first render starts at
/// rest, as with `initial={false}`, so the server render and the hydration
/// agree.
pub fn use_presence(
    is_shown: impl Into<Signal<bool>>,
    motion: impl Into<Signal<PresenceMotion>>,
) -> Presence {
    let is_shown = is_shown.into();
    let motion = motion.into();
    let first_shown = is_shown.get_untracked();
    let first = PresenceState::first(first_shown);
    start(is_shown, motion, first)
}

/// Starts a presence at `first`, following `is_shown`.
fn start(is_shown: Signal<bool>, motion: Signal<PresenceMotion>, first: PresenceState) -> Presence {
    let state = RwSignal::new(first);
    let element = RwSignal::new_local(None);
    let node = PresenceNode(element);
    let timer = StoredValue::new(None);
    let presence = Presence {
        state,
        motion,
        node,
        timer,
    };

    // Effects run after mount, and never on the server.
    Effect::new(move |_| presence.follow_shown(is_shown));
    Effect::new(move |_| presence.drive());
    on_cleanup(move || presence.stop());
    presence
}

fn is_waiting_in(running: &RunningTimer, current: PresenceState) -> bool {
    let Some((started_in, _)) = running else {
        return false;
    };
    *started_in == current
}

fn read(element: &Element, reading: PresenceReading) -> f64 {
    match reading {
        PresenceReading::ContentHeight => {
            let height = element.scroll_height();
            f64::from(height)
        }
        PresenceReading::Height => {
            let rect = element.get_bounding_client_rect();
            rect.height()
        }
    }
}

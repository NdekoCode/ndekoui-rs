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
//!
//! In a keyed list, `use_presence_list` hands each row a `PresenceRow`, and
//! the row's component plays it with `use_row_presence`, drawing its element
//! without a `Show`: the list keeps the row until it has left. A list that
//! pops its leaving rows adds each row's pin to its style.

use std::sync::Arc;
use std::time::Duration;

use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use ndekoui_core::motion::{
    PopBox, PresenceMotion, PresencePhase, PresenceReading, PresenceState, PresenceStep, with_pin,
};
use web_sys::Element;

use super::pop::PopMark;

const MILLISECONDS_PER_SECOND: f64 = 1000.0;
const STYLE: &str = "style";

/// The timer of the transition an element waits for, with the state it
/// was started in.
type RunningTimer = Option<(PresenceState, TimeoutHandle)>;

/// What a row calls once it has left, so its list can drop it.
pub(super) type OnLeft = Arc<dyn Fn() + Send + Sync>;

/// The element a presence moves, whatever its tag: give it to the
/// element's `node_ref`.
#[derive(Clone, Copy)]
pub struct PresenceNode {
    element: RwSignal<Option<Element>, LocalStorage>,
    /// Set for a row of a list that pops its leaving rows: the mark that
    /// lets the list find the element in the page.
    mark: Option<PopMark>,
}

impl<E: ElementType> NodeRefContainer<E> for PresenceNode {
    fn load(self, element: &Element) {
        if let Some(mark) = self.mark {
            mark.mark(element);
        }
        let loaded = element.clone();
        self.element.set(Some(loaded));
    }
}

/// What a row of a keyed list gives its presence: hand it to
/// `use_row_presence` in the row's component. `use_presence_list` makes it.
#[derive(Clone)]
pub struct PresenceRow {
    pub(super) is_present: ArcSignal<bool>,
    pub(super) starts_at_rest: bool,
    pub(super) on_left: OnLeft,
    /// Where the row is pinned while it leaves a list that pops it.
    pub(super) pin: ArcSignal<Option<PopBox>>,
    pub(super) mark: Option<PopMark>,
}

/// How a list that pops its leaving rows reaches a row: the pin the row
/// takes while it leaves, and the mark its element carries.
#[derive(Clone, Copy)]
struct RowPop {
    pin: Signal<Option<PopBox>>,
    mark: Option<PopMark>,
}

impl RowPop {
    /// For an element no list pops.
    fn none() -> Self {
        let pin = Signal::stored(None);
        Self { pin, mark: None }
    }
}

/// A presence played on one element.
#[derive(Clone, Copy)]
pub struct Presence {
    state: RwSignal<PresenceState>,
    motion: Signal<PresenceMotion>,
    node: PresenceNode,
    timer: StoredValue<RunningTimer>,
    /// Set for a row of a keyed list.
    row: StoredValue<Option<OnLeft>>,
    /// Where the element is pinned while it leaves, out of the flow.
    pin: Signal<Option<PopBox>>,
}

impl Presence {
    /// Whether the element is in the page: while it is shown, and while it
    /// leaves. Draw the element under a `Show` that reads it.
    pub fn is_mounted(&self) -> bool {
        let state = self.state.get();
        state.is_mounted()
    }

    /// The element's inline style: its look, with the transition that moves
    /// it while it enters or leaves, and its pin while a list pops it out of
    /// the flow.
    pub fn style(&self) -> String {
        let state = self.state.get();
        let motion = self.motion.get();
        let look = motion.style(&state);
        let pin = self.pin.get();
        with_pin(look, pin.as_ref())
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
        let toggled = current.toggled(shown, &motion);
        let next = self.kept(toggled);
        let has_changed = next != current;
        if has_changed {
            self.change_state(next);
        }
    }

    /// A row of a list stays in the page once it has left, until the list
    /// drops it.
    fn kept(self, next: PresenceState) -> PresenceState {
        let is_row = self.row.with_value(Option::is_some);
        if is_row {
            return next.in_list();
        }
        next
    }

    /// Moves the element to `next`. An element that has gone out of the
    /// page is forgotten at once, so a reading for the next one waits until
    /// it loads. A row that has left tells its list.
    fn change_state(self, next: PresenceState) {
        self.state.set(next);
        let has_gone = next.phase == PresencePhase::Absent;
        if has_gone {
            self.node.element.set(None);
        }
        let has_left = next.phase == PresencePhase::Left;
        if has_left {
            self.tell_left();
        }
    }

    fn tell_left(self) {
        let on_left = self.row.get_value();
        if let Some(on_left) = on_left {
            on_left();
        }
    }

    /// Takes the step the state asks for: reads the element at once, or
    /// waits for its transition to end.
    fn drive(self) {
        let current = self.state.get();
        let element = self.node.element.get();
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
        let pin = self.pin.get_untracked();
        let mut next = current;
        while let PresenceStep::Read(reading) = next.step(motion) {
            let value = read(&element, reading);
            next = next.measured(value);
            let look = motion.style(&next);
            let style = with_pin(look, pin.as_ref());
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
        let settled = current.settled();
        let next = self.kept(settled);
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
    let pop = RowPop::none();
    start(is_shown, motion, first, None, pop)
}

/// Plays `motion` on the element of a row of a keyed list, from the
/// `PresenceRow` the list gave the row. A row of the list's first render
/// starts at rest; a row added later enters from its `initial` look. When
/// its key goes, it leaves to its `exit` look and stays there until the
/// list drops every row that has left.
pub fn use_row_presence(row: PresenceRow, motion: impl Into<Signal<PresenceMotion>>) -> Presence {
    let PresenceRow {
        is_present,
        starts_at_rest,
        on_left,
        pin,
        mark,
    } = row;
    let is_shown = Signal::from(is_present);
    let motion = motion.into();
    let first = PresenceState::first_in_list(starts_at_rest);
    let pin = Signal::from(pin);
    let pop = RowPop { pin, mark };
    start(is_shown, motion, first, Some(on_left), pop)
}

/// Starts a presence at `first`, following `is_shown`.
fn start(
    is_shown: Signal<bool>,
    motion: Signal<PresenceMotion>,
    first: PresenceState,
    row: Option<OnLeft>,
    pop: RowPop,
) -> Presence {
    let state = RwSignal::new(first);
    let element = RwSignal::new_local(None);
    let node = PresenceNode {
        element,
        mark: pop.mark,
    };
    let timer = StoredValue::new(None);
    let row = StoredValue::new(row);
    let presence = Presence {
        state,
        motion,
        node,
        timer,
        row,
        pin: pop.pin,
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

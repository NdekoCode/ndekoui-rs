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
//! Each move runs as a CSS transition dated from the change, as motion dates
//! its animations, so the first frame the page draws shows it under way, and
//! the element waits for its transitions to end and for the page to draw the
//! frame they end on. A look that sets
//! `height: auto` measures `scrollHeight`, which leaves out the border: draw
//! a border on a child of the moving element.
//!
//! In a keyed list, `use_presence_list` hands each row a `PresenceRow`, and
//! the row's component plays it with `use_row_presence`, drawing its element
//! without a `Show`: the list keeps the row until it has left. A list that
//! pops its leaving rows adds each row's pin to its style.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::JsValue;
use ndekoui_core::motion::{
    PopBox, PresenceMotion, PresencePhase, PresenceReading, PresenceState, PresenceStep, with_pin,
};
use wasm_bindgen_futures::JsFuture;
use web_sys::Element;

use super::pop::PopMark;
use super::timeline::{
    all_ended, change_start, date_transitions, listen_for_changes, mark_change, post_task,
};

const MILLISECONDS_PER_SECOND: f64 = 1000.0;
const STYLE: &str = "style";

/// How an element waits for its move to end.
#[derive(Clone, Copy)]
enum Waiting {
    /// A timer of the move's length, for a move the page runs no transition
    /// for.
    Timer(TimeoutHandle),
    /// The element's transitions, dated from the change. The number tells
    /// the running wait from one a new state has stopped.
    Transitions(u64),
}

/// The wait an element runs, with the state it was started in.
type RunningWait = Option<(PresenceState, Waiting)>;

/// The number of the next wait for transitions.
static NEXT_WAIT: AtomicU64 = AtomicU64::new(0);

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
    waiting: StoredValue<RunningWait>,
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
    /// waits for its move to end.
    fn drive(self) {
        let current = self.state.get();
        let element = self.node.element.get();
        let is_waiting = self
            .waiting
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
            PresenceStep::Wait(milliseconds) => self.wait(current, milliseconds, element),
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

    /// Settles the state once the move has played. The element's
    /// transitions are dated from the moment their change began, as motion
    /// dates its animations from the moment React has drawn the change, so
    /// the first frame the page draws shows them under way, and the state
    /// settles when they finish. A move the page
    /// runs no transition for, such as one to the look the element already
    /// has, settles after its length.
    fn wait(self, current: PresenceState, milliseconds: f64, element: Option<Element>) {
        let dated = self.date_moves(current, element);
        let has_transitions = !dated.is_empty();
        if has_transitions {
            self.wait_for_transitions(current, &dated);
            return;
        }
        self.wait_for_timer(current, milliseconds);
    }

    /// Gives the element the style of `current`, which the page may not
    /// have yet, so its transitions start, then dates them from the moment
    /// their change began.
    fn date_moves(self, current: PresenceState, element: Option<Element>) -> Vec<JsValue> {
        let Some(element) = element else {
            return Vec::new();
        };
        let Some(start) = change_start() else {
            return Vec::new();
        };
        let motion = self.motion.get_untracked();
        let look = motion.style(&current);
        let pin = self.pin.get_untracked();
        let style = with_pin(look, pin.as_ref());
        let _ = element.set_attribute(STYLE, &style);
        let properties = motion.moving_properties(&current);
        date_transitions(&element, &properties, start)
    }

    /// Settles once the transitions have ended, in a task posted after the
    /// end, so the page draws the frame they end on first: motion's page
    /// drops a finished element in such a task too. A new state cancels the
    /// transitions and takes over the wait; a transition cancelled while the
    /// wait still runs, as when an ancestor stops being drawn, lands the
    /// element at its look at once, as a move that cannot play does.
    fn wait_for_transitions(self, current: PresenceState, dated: &[JsValue]) {
        let number = NEXT_WAIT.fetch_add(1, Ordering::Relaxed);
        let waiting = Waiting::Transitions(number);
        self.waiting.set_value(Some((current, waiting)));
        let ended = all_ended(dated);
        let ending = JsFuture::from(ended);
        spawn_local(async move {
            let _ = ending.await;
            post_task(move || self.settle_wait(number));
        });
    }

    /// Settles the state if the wait numbered `number` still runs.
    fn settle_wait(self, number: u64) {
        let is_running = self.is_running(number);
        if is_running {
            self.settle();
        }
    }

    fn wait_for_timer(self, current: PresenceState, milliseconds: f64) {
        let seconds = milliseconds / MILLISECONDS_PER_SECOND;
        let duration = Duration::try_from_secs_f64(seconds);
        let duration = duration.unwrap_or(Duration::ZERO);
        let started = set_timeout_with_handle(move || self.settle(), duration);
        let Ok(handle) = started else {
            self.settle();
            return;
        };
        let waiting = Waiting::Timer(handle);
        self.waiting.set_value(Some((current, waiting)));
    }

    /// Whether the wait numbered `number` still runs: no new state has
    /// stopped it, and the element is still in use.
    fn is_running(self, number: u64) -> bool {
        let running = self.waiting.try_get_value();
        let Some(Some((_, Waiting::Transitions(running_number)))) = running else {
            return false;
        };
        running_number == number
    }

    /// Settles the state. The moves this asks for, such as the next row of
    /// a list entering once this one has left, are dated from now.
    fn settle(self) {
        mark_change();
        self.waiting.set_value(None);
        let current = self.state.get_untracked();
        let settled = current.settled();
        let next = self.kept(settled);
        self.change_state(next);
    }

    fn stop(self) {
        let running = self.waiting.get_value();
        self.waiting.set_value(None);
        let Some((_, Waiting::Timer(handle))) = running else {
            return;
        };
        handle.clear();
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
    let waiting = StoredValue::new(None);
    let row = StoredValue::new(row);
    let presence = Presence {
        state,
        motion,
        node,
        waiting,
        row,
        pin: pop.pin,
    };

    // Effects run after mount, and never on the server.
    Effect::new(move |_| listen_for_changes());
    Effect::new(move |_| presence.follow_shown(is_shown));
    Effect::new(move |_| presence.drive());
    on_cleanup(move || presence.stop());
    presence
}

fn is_waiting_in(running: &RunningWait, current: PresenceState) -> bool {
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
        PresenceReading::ContentWidth => {
            let width = element.scroll_width();
            f64::from(width)
        }
        PresenceReading::Width => {
            let rect = element.get_bounding_client_rect();
            rect.width()
        }
    }
}

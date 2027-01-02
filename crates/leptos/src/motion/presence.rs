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

#[derive(Clone, Copy)]
enum Waiting {
    Timer(TimeoutHandle),
    Transitions(u64),
}

type RunningWait = Option<(PresenceState, Waiting)>;

static NEXT_WAIT: AtomicU64 = AtomicU64::new(0);

pub(super) type OnLeft = Arc<dyn Fn() + Send + Sync>;

#[derive(Clone, Copy)]
pub struct PresenceNode {
    element: RwSignal<Option<Element>, LocalStorage>,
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

#[derive(Clone)]
pub struct PresenceRow {
    pub(super) is_present: ArcSignal<bool>,
    pub(super) starts_at_rest: bool,
    pub(super) on_left: OnLeft,
    pub(super) pin: ArcSignal<Option<PopBox>>,
    pub(super) mark: Option<PopMark>,
}

#[derive(Clone, Copy)]
struct RowPop {
    pin: Signal<Option<PopBox>>,
    mark: Option<PopMark>,
}

impl RowPop {
    fn none() -> Self {
        let pin = Signal::stored(None);
        Self { pin, mark: None }
    }
}

#[derive(Clone, Copy)]
pub struct Presence {
    state: RwSignal<PresenceState>,
    motion: Signal<PresenceMotion>,
    node: PresenceNode,
    waiting: StoredValue<RunningWait>,
    row: StoredValue<Option<OnLeft>>,
    pin: Signal<Option<PopBox>>,
}

impl Presence {
    pub fn is_mounted(&self) -> bool {
        let state = self.state.get();
        state.is_mounted()
    }

    pub fn style(&self) -> String {
        let state = self.state.get();
        let motion = self.motion.get();
        let look = motion.style(&state);
        let pin = self.pin.get();
        with_pin(look, pin.as_ref())
    }

    pub fn node(&self) -> PresenceNode {
        self.node
    }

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

    fn kept(self, next: PresenceState) -> PresenceState {
        let is_row = self.row.with_value(Option::is_some);
        if is_row {
            return next.in_list();
        }
        next
    }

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

    fn read_through(
        self,
        current: PresenceState,
        motion: &PresenceMotion,
        element: Option<Element>,
    ) {
        let Some(element) = element else {
            return;
        };
        let pin = self.pin.get_untracked();
        let look = motion.style(&current);
        let mut painted = with_pin(look, pin.as_ref());
        let mut next = current;
        while let PresenceStep::Read(reading) = next.step(motion) {
            let value = read(&element, reading);
            next = next.measured(value);
            let look = motion.style(&next);
            let style = with_pin(look, pin.as_ref());
            repaint(&element, &painted, &style);
            painted = style;
        }
        self.state.set(next);
    }

    fn wait(self, current: PresenceState, milliseconds: f64, element: Option<Element>) {
        let dated = self.date_moves(current, element);
        let has_transitions = !dated.is_empty();
        if has_transitions {
            self.wait_for_transitions(current, &dated);
            return;
        }
        self.wait_for_timer(current, milliseconds);
    }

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
        // Written again only when it changed: the item may add its own declarations beside the look.
        let written = element.get_attribute(STYLE).unwrap_or_default();
        let is_painted = written.contains(&style);
        if !is_painted {
            let _ = element.set_attribute(STYLE, &style);
        }
        let properties = motion.moving_properties(&current);
        date_transitions(&element, &properties, start)
    }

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

    fn is_running(self, number: u64) -> bool {
        let running = self.waiting.try_get_value();
        let Some(Some((_, Waiting::Transitions(running_number)))) = running else {
            return false;
        };
        running_number == number
    }

    fn settle(self) {
        mark_change();
        self.waiting.set_value(None);
        let Some(current) = self.state.try_get_untracked() else {
            return;
        };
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

/// Replaces the painted look with the next one: the declarations the item adds beside it stay.
fn repaint(element: &Element, painted: &str, style: &str) {
    let written = element.get_attribute(STYLE).unwrap_or_default();
    let own = written.replacen(painted, "", 1);
    let has_own = !own.is_empty();
    if has_own {
        let kept = format!("{own};{style}");
        let _ = element.set_attribute(STYLE, &kept);
        return;
    }
    let _ = element.set_attribute(STYLE, style);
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

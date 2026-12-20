use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_core::motion::{
    PresenceMotion, PresencePhase, PresenceReading, PresenceState, PresenceStep,
};

use super::pop::PopMark;
use super::timeline::{CHANGE_CLOCK, js_list, listen_for_changes};

const MARK_SLOT: &str = "__MARK__";
const PROPERTIES_SLOT: &str = "__PROPERTIES__";
const MILLISECONDS_SLOT: &str = "__MILLISECONDS__";

const WAIT_FOR_MOVE: &str = r#"
const start = clock.start();
const selector = `[data-ndekoui-presence="__MARK__"]`;
const element = document.querySelector(selector);
const properties = __PROPERTIES__;
const moving = [];
const canList = Boolean(element?.getAnimations);
if (canList) {
  for (const animation of element.getAnimations()) {
    const isMoving = properties.includes(animation.transitionProperty);
    if (!isMoving) {
      continue;
    }
    animation.startTime = start;
    moving.push(animation);
  }
}
const hasMoves = moving.length > 0;
if (!hasMoves) {
  await new Promise((resolve) => setTimeout(resolve, __MILLISECONDS__));
  clock.mark();
  return true;
}
const finishing = moving.map((animation) => animation.finished);
await Promise.allSettled(finishing);
await new Promise((resolve) => {
  const channel = new MessageChannel();
  channel.port1.onmessage = resolve;
  channel.port2.postMessage(null);
});
clock.mark();
return true;
"#;

static NEXT_PRESENCE: AtomicU64 = AtomicU64::new(0);

type RunningStep = Option<(PresenceState, Task)>;

type MountedElement = Option<Rc<MountedData>>;

pub(super) type OnLeft = Rc<dyn Fn()>;

#[derive(Clone)]
pub struct PresenceRow {
    pub(super) is_present: bool,
    pub(super) starts_at_rest: bool,
    pub(super) on_left: OnLeft,
    pub(super) mark: Option<PopMark>,
}

impl PartialEq for PresenceRow {
    fn eq(&self, other: &Self) -> bool {
        let same_presence = self.is_present == other.is_present;
        let same_start = self.starts_at_rest == other.starts_at_rest;
        let same_mark = self.mark == other.mark;
        same_presence && same_start && same_mark
    }
}

#[derive(Clone, Copy)]
pub struct Presence {
    state: Signal<PresenceState>,
    motion: PresenceMotion,
    element: Signal<MountedElement>,
    latest_motion: CopyValue<PresenceMotion>,
    running: CopyValue<RunningStep>,
    row: CopyValue<Option<OnLeft>>,
    mark: Option<PopMark>,
    number: u64,
}

impl Presence {
    pub fn is_mounted(&self) -> bool {
        let state = *self.state.read();
        state.is_mounted()
    }

    pub fn style(&self) -> String {
        let state = *self.state.read();
        self.motion.style(&state)
    }

    pub fn pop_id(&self) -> Option<String> {
        let mark = self.mark?;
        let is_mounted = self.element.read().is_some();
        if !is_mounted {
            return None;
        }
        let value = mark.value();
        Some(value)
    }

    pub fn mark(&self) -> Option<String> {
        let is_mounted = self.element.read().is_some();
        if !is_mounted {
            return None;
        }
        let number = self.number;
        let value = number.to_string();
        Some(value)
    }

    pub fn on_mounted(&self, event: MountedEvent) {
        let data = event.data();
        let mut element = self.element;
        element.set(Some(data));
    }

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

    fn kept(self, next: PresenceState) -> PresenceState {
        let is_row = self.row.with_peek(Option::is_some);
        if is_row {
            return next.in_list();
        }
        next
    }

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

    async fn wait(self, current: PresenceState, milliseconds: f64) {
        let motion = *self.latest_motion.peek();
        let properties = motion.moving_properties(&current);
        let script = wait_script(self.number, &properties, milliseconds);
        let waiting = document::eval(&script);
        let _ = waiting.join::<bool>().await;
        let is_stale = *self.state.peek() != current;
        if is_stale {
            return;
        }
        let settled = current.settled();
        let next = self.kept(settled);
        self.change_state(next);
    }
}

pub fn use_presence(is_shown: bool, motion: PresenceMotion) -> Presence {
    let first = PresenceState::first(is_shown);
    use_started(is_shown, motion, first, None, None)
}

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

fn use_started(
    is_shown: bool,
    motion: PresenceMotion,
    first: PresenceState,
    on_left: Option<OnLeft>,
    mark: Option<PopMark>,
) -> Presence {
    let number = use_hook(next_presence_number);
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
        number,
    };

    let follow = use_reactive((&is_shown,), move |(is_shown,)| {
        presence.follow_shown(is_shown);
    });
    use_effect(listen_for_changes);
    use_effect(follow);
    use_effect(move || presence.drive());
    presence
}

fn next_presence_number() -> u64 {
    NEXT_PRESENCE.fetch_add(1, Ordering::Relaxed)
}

fn wait_script(number: u64, properties: &[&str], milliseconds: f64) -> String {
    let mark = number.to_string();
    let list = js_list(properties);
    let length = milliseconds.to_string();
    let script = WAIT_FOR_MOVE.replace(MARK_SLOT, &mark);
    let script = script.replace(PROPERTIES_SLOT, &list);
    let script = script.replace(MILLISECONDS_SLOT, &length);
    format!("{CHANGE_CLOCK}{script}")
}

fn is_running_in(running: &RunningStep, current: PresenceState) -> bool {
    let Some((started_in, _)) = running else {
        return false;
    };
    *started_in == current
}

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
        PresenceReading::ContentWidth => {
            let size = mounted.get_scroll_size().await;
            let size = size.ok()?;
            Some(size.width)
        }
        PresenceReading::Width => {
            let rect = mounted.get_client_rect().await;
            let rect = rect.ok()?;
            Some(rect.width())
        }
    }
}

fn moved_on(current: PresenceState, value: Option<f64>) -> PresenceState {
    let Some(value) = value else {
        return current.unmeasured();
    };
    current.measured(value)
}

use std::cell::RefCell;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::Document;
use dioxus::prelude::*;
use ndekoui_core::motion::Transition;

const MARK_SLOT: &str = "__MARK__";
const GROUP_SLOT: &str = "__GROUP__";
const DURATION_SLOT: &str = "__DURATION__";
const EASING_SLOT: &str = "__EASING__";
const FALLBACK_SLOT: &str = "__FALLBACK__";
const KEEPS_SIZE_SLOT: &str = "__KEEPS_SIZE__";

const KEEP_BOX: &str = r#"
const element = document.querySelector(`[data-ndekoui-travel="__MARK__"]`);
if (!element) {
  return;
}
window.__ndekouiTravel ??= new Map();
const rect = element.getBoundingClientRect();
const left = rect.left + window.scrollX;
const top = rect.top + window.scrollY;
const box = { left, top, width: rect.width, height: rect.height };
window.__ndekouiTravel.set("__GROUP__", box);
"#;

const FORGET_BOX: &str = r#"
const boxes = window.__ndekouiTravel;
if (!boxes) {
  return;
}
for (const key of [...boxes.keys()]) {
  const isGroupBox = key.startsWith("__GROUP__-");
  if (isGroupBox) {
    boxes.delete(key);
  }
}
"#;

const TRAVEL: &str = r#"
const element = document.querySelector(`[data-ndekoui-travel="__MARK__"]`);
if (!element) {
  return;
}
const last = window.__ndekouiTravel?.get("__GROUP__");
if (!last) {
  return;
}
const query = window.matchMedia("(prefers-reduced-motion: reduce)");
if (query.matches) {
  return;
}
const rect = element.getBoundingClientRect();
const left = rect.left + window.scrollX;
const top = rect.top + window.scrollY;
const current = { left, top, width: rect.width, height: rect.height };
let start = last;
if (__KEEPS_SIZE__) {
  start = { ...last, width: current.width, height: current.height };
}
const hasSize = (box) => {
  const hasWidth = box.width > 0;
  const hasHeight = box.height > 0;
  return hasWidth && hasHeight;
};
const hasLastSize = hasSize(start);
const hasCurrentSize = hasSize(current);
const haveSizes = hasLastSize && hasCurrentSize;
if (!haveSizes) {
  return;
}
const settledScale = (scale) => {
  const distance = Math.abs(scale - 1);
  const isNear = distance <= 0.0001;
  const isUnknown = Number.isNaN(scale);
  if (isNear || isUnknown) {
    return 1;
  }
  return scale;
};
const settledMove = (distance) => {
  const magnitude = Math.abs(distance);
  const isNear = magnitude <= 0.01;
  const isUnknown = Number.isNaN(distance);
  if (isNear || isUnknown) {
    return 0;
  }
  return distance;
};
const axisMove = (lastStart, lastLength, start, length) => {
  const rawScale = lastLength / length;
  const scale = settledScale(rawScale);
  const lastHalf = lastLength * 0.5;
  const lastCentre = lastStart + lastHalf;
  const half = length * 0.5;
  const centre = start + half;
  const rawMove = lastCentre - centre;
  const centreMove = settledMove(rawMove);
  const shrink = 1 - scale;
  const lostLength = length * shrink;
  const centring = lostLength * 0.5;
  const cornerMove = centreMove + centring;
  const hasStayed = centreMove === 0;
  const hasKeptLength = scale === 1;
  const isStill = hasStayed && hasKeptLength;
  return { scale, cornerMove, isStill };
};
const across = axisMove(start.left, start.width, current.left, current.width);
const down = axisMove(start.top, start.height, current.top, current.height);
const isStill = across.isStill && down.isStill;
if (isStill) {
  return;
}
const moved = `translate(${across.cornerMove}px, ${down.cornerMove}px)`;
const scaled = `scale(${across.scale}, ${down.scale})`;
const transform = `${moved} ${scaled}`;
const keyframes = [
  { transform, transformOrigin: "0 0" },
  { transform: "none", transformOrigin: "0 0" },
];
const play = (easing) => {
  if (!easing) {
    return false;
  }
  try {
    element.animate(keyframes, { duration: __DURATION__, easing });
    return true;
  } catch {
    return false;
  }
};
const isPlaying = play("__EASING__");
if (!isPlaying) {
  play("__FALLBACK__");
}
"#;

static NEXT_GROUP: AtomicU64 = AtomicU64::new(0);

const GROUP_PART: u64 = 0;
static NEXT_INDICATOR: AtomicU64 = AtomicU64::new(0);

type MountedPage = Rc<RefCell<Option<Rc<dyn Document>>>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TravelGroup {
    number: u64,
    part: u64,
}

impl TravelGroup {
    pub fn part(self, key: &str) -> Self {
        let part = part_number_of(key);
        Self { part, ..self }
    }

    fn value(self) -> String {
        let number = self.number;
        let part = self.part;
        format!("{number}-{part}")
    }

    fn forget(self, page: &Rc<dyn Document>) {
        let group = self.number.to_string();
        let script = FORGET_BOX.replace(GROUP_SLOT, &group);
        let _ = page.eval(script);
    }
}

pub fn use_travel_group() -> TravelGroup {
    let number = use_hook(next_group_number);
    let group = TravelGroup {
        number,
        part: GROUP_PART,
    };
    let page = use_hook(MountedPage::default);
    let mounted_page = page.clone();
    use_effect(move || {
        let current = document::document();
        *mounted_page.borrow_mut() = Some(current);
    });
    use_drop(move || {
        let mounted = page.take();
        if let Some(mounted) = mounted {
            group.forget(&mounted);
        }
    });
    group
}

#[derive(Clone, Copy, PartialEq)]
pub struct Travel {
    group: TravelGroup,
    number: u64,
    is_mounted: Signal<bool>,
    keeps_size: bool,
}

impl Travel {
    pub fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        let value = self.mark_value();
        Some(value)
    }

    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    fn mark_value(self) -> String {
        let group = self.group.number;
        let indicator = self.number;
        format!("{group}-{indicator}")
    }

    fn arrive(self, page: &Rc<dyn Document>, transition: &Transition) {
        let milliseconds = transition.milliseconds();
        let has_duration = milliseconds > 0.0;
        if !has_duration {
            return;
        }
        let timing = transition.css_timing();
        let fallback = transition.css_fallback_timing();
        let fallback_easing = fallback.map(|timing| timing.easing);
        let fallback_text = fallback_easing.unwrap_or_default();
        let mark = self.mark_value();
        let group = self.group.value();
        let duration = milliseconds.to_string();
        let easing = js_text(&timing.easing);
        let fallback = js_text(&fallback_text);
        let script = TRAVEL.replace(MARK_SLOT, &mark);
        let script = script.replace(GROUP_SLOT, &group);
        let script = script.replace(DURATION_SLOT, &duration);
        let script = script.replace(EASING_SLOT, &easing);
        let script = script.replace(FALLBACK_SLOT, &fallback);
        let keeps_size = self.keeps_size.to_string();
        let script = script.replace(KEEPS_SIZE_SLOT, &keeps_size);
        let _ = page.eval(script);
    }

    fn leave(self, page: &Rc<dyn Document>) {
        let mark = self.mark_value();
        let group = self.group.value();
        let script = KEEP_BOX.replace(MARK_SLOT, &mark);
        let script = script.replace(GROUP_SLOT, &group);
        let _ = page.eval(script);
    }
}

pub fn use_travel(group: TravelGroup, transition: Transition) -> Travel {
    use_travel_sized(group, transition, false)
}

pub fn use_position_travel(group: TravelGroup, transition: Transition) -> Travel {
    use_travel_sized(group, transition, true)
}

fn use_travel_sized(group: TravelGroup, transition: Transition, keeps_size: bool) -> Travel {
    let number = use_hook(next_indicator_number);
    let is_mounted = use_signal(|| false);
    let mut latest_transition = use_hook(|| CopyValue::new(transition));
    latest_transition.set(transition);
    let page = use_hook(MountedPage::default);
    let travel = Travel {
        group,
        number,
        is_mounted,
        keeps_size,
    };

    let arrival_page = page.clone();
    use_effect(move || {
        let has_mounted = is_mounted();
        if !has_mounted {
            return;
        }
        let current = document::document();
        let current_transition = *latest_transition.peek();
        travel.arrive(&current, &current_transition);
        *arrival_page.borrow_mut() = Some(current);
    });
    use_drop(move || {
        let mounted = page.take();
        if let Some(mounted) = mounted {
            travel.leave(&mounted);
        }
    });
    travel
}

fn part_number_of(key: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    hasher.finish()
}

fn next_group_number() -> u64 {
    NEXT_GROUP.fetch_add(1, Ordering::Relaxed)
}

fn next_indicator_number() -> u64 {
    NEXT_INDICATOR.fetch_add(1, Ordering::Relaxed)
}

fn js_text(value: &str) -> String {
    let escaped = value.replace('\\', "\\\\");
    escaped.replace('"', "\\\"")
}

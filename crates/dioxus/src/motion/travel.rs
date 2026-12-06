//! The travelling indicator for Dioxus, as motion's `layoutId` moves one:
//! the active choice of a group draws the indicator, and when the choice
//! changes, the new indicator starts where the last one was drawn and
//! travels to its own place.
//!
//! ```ignore
//! // Once per group, as React's `useId()` gives the `layoutId`:
//! let travel = use_travel_group();
//! // In the component that draws the indicator in the active choice:
//! let indicator = use_travel(travel, transition);
//! rsx! {
//!     span {
//!         class: "absolute inset-0",
//!         "data-ndekoui-travel": indicator.mark(),
//!         onmounted: move |event| indicator.on_mounted(event),
//!     }
//! }
//! ```
//!
//! Scripts read and move the element, since Dioxus desktop and mobile run
//! Rust outside the webview. The element carries its `data-ndekoui-travel`
//! mark once it has mounted, so the scripts find it and the server render
//! has none. When its component goes away, a script reads where the
//! indicator stands and keeps that box in the page for its group: Dioxus
//! web runs the script at once and writes the render to the page after it,
//! so the script reads the indicator where it stood, as motion reads it
//! before React removes it. The new indicator travels with the Web
//! Animations API, so its inline style stays the render's, and nothing runs
//! once it has arrived. The script follows the rules of `travel_start` in
//! `ndekoui-core`.
//!
//! Ported from `motion-dom` 14.9.1, MIT License, Copyright (c) 2024 Motion
//! B.V. THIRD_PARTY_NOTICES.md holds the full notice.

use std::cell::RefCell;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::Document;
use dioxus::prelude::*;
use ndekoui_core::motion::Transition;

/// Where a script takes the mark of the indicator it reaches.
const MARK_SLOT: &str = "__MARK__";
/// Where a script takes the number of the indicator's group.
const GROUP_SLOT: &str = "__GROUP__";
/// Where the travel script takes its length, in milliseconds.
const DURATION_SLOT: &str = "__DURATION__";
/// Where the travel script takes its timing function.
const EASING_SLOT: &str = "__EASING__";
/// Where the travel script takes the timing function for engines without
/// `linear()`, or nothing.
const FALLBACK_SLOT: &str = "__FALLBACK__";
/// Where the travel script takes whether the indicator keeps its own size.
const KEEPS_SIZE_SLOT: &str = "__KEEPS_SIZE__";

/// Keeps where the indicator marked `__MARK__` stands, from the top left
/// corner of the document, for the group `__GROUP__`.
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

/// Forgets the boxes the group `__GROUP__` and its parts keep.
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

/// Plays the travel of the indicator marked `__MARK__`, from the box its
/// group keeps to its own place, as `travel_start` gives it: nothing for a
/// group's first indicator, with reduced motion, for a box without size or
/// when the boxes are the same within motion's precision. An indicator that
/// keeps its size starts from the kept box's corner at its own size.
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

/// The number of the next group.
static NEXT_GROUP: AtomicU64 = AtomicU64::new(0);

/// The part of a group that is the group itself.
const GROUP_PART: u64 = 0;
/// The number of the next indicator.
static NEXT_INDICATOR: AtomicU64 = AtomicU64::new(0);

/// The page's scripts, once the component has mounted. A component that
/// never mounted, as on the server, has none and runs no script.
type MountedPage = Rc<RefCell<Option<Rc<dyn Document>>>>;

/// A group of choices that share one travelling indicator, as one
/// `layoutId`: the page keeps where its last indicator was drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TravelGroup {
    number: u64,
    part: u64,
}

impl TravelGroup {
    /// The group of one item of a list, as a `layoutId` made from the
    /// item's `key`: each part keeps its own last box, so an item that
    /// moves to another list travels from where it stood.
    pub fn part(self, key: &str) -> Self {
        let part = part_number_of(key);
        Self { part, ..self }
    }

    /// The name of the box this group or part keeps in the page's scripts.
    fn value(self) -> String {
        let number = self.number;
        let part = self.part;
        format!("{number}-{part}")
    }

    /// Lets the page forget the last boxes of the group and its parts.
    fn forget(self, page: &Rc<dyn Document>) {
        let group = self.number.to_string();
        let script = FORGET_BOX.replace(GROUP_SLOT, &group);
        // The script needs no answer: it runs on its own.
        let _ = page.eval(script);
    }
}

/// Starts a group of choices that share one travelling indicator, once per
/// group, as React's `useId()` gives the group its `layoutId`. Hand it to
/// the component that draws the indicator, for example through a context.
pub fn use_travel_group() -> TravelGroup {
    let number = use_hook(next_group_number);
    let group = TravelGroup {
        number,
        part: GROUP_PART,
    };
    let page = use_hook(MountedPage::default);
    let mounted_page = page.clone();
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let current = document::document();
        *mounted_page.borrow_mut() = Some(current);
    });
    // The group's indicators, drawn below it, go away before it does.
    use_drop(move || {
        let mounted = page.take();
        if let Some(mounted) = mounted {
            group.forget(&mounted);
        }
    });
    group
}

/// The indicator of a group, drawn in the active choice.
#[derive(Clone, Copy, PartialEq)]
pub struct Travel {
    group: TravelGroup,
    number: u64,
    is_mounted: Signal<bool>,
    keeps_size: bool,
}

impl Travel {
    /// The value of the element's `data-ndekoui-travel` attribute: write
    /// `"data-ndekoui-travel": indicator.mark()`. It comes once the element
    /// has mounted, so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        let value = self.mark_value();
        Some(value)
    }

    /// Give it the element's `onmounted` event.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    /// The mark: its group's number and its own.
    fn mark_value(self) -> String {
        let group = self.group.number;
        let indicator = self.number;
        format!("{group}-{indicator}")
    }

    /// Plays the travel from the box the group keeps, once the page shows
    /// the mark.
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
        // The script needs no answer: it runs on its own.
        let _ = page.eval(script);
    }

    /// Keeps where the indicator stands for its group, while the page
    /// still has it.
    fn leave(self, page: &Rc<dyn Document>) {
        let mark = self.mark_value();
        let group = self.group.value();
        let script = KEEP_BOX.replace(MARK_SLOT, &mark);
        let script = script.replace(GROUP_SLOT, &group);
        // The script needs no answer: it runs on its own.
        let _ = page.eval(script);
    }
}

/// Draws the indicator of `group` on the element that writes `mark()` and
/// hands its `onmounted` event to `on_mounted`. Once the page has it, it
/// travels with `transition` from where the group's last indicator was
/// drawn. It shows at once in its place when it is the group's first, or
/// with reduced motion. When its component goes away, the group keeps
/// where it stood, for the next one.
pub fn use_travel(group: TravelGroup, transition: Transition) -> Travel {
    use_travel_sized(group, transition, false)
}

/// Draws the indicator of `group` as `use_travel` does, but it keeps its
/// own size as it travels and only its position moves, as an element with
/// `layout='position'` and a `layoutId`.
pub fn use_position_travel(group: TravelGroup, transition: Transition) -> Travel {
    use_travel_sized(group, transition, true)
}

/// Starts an indicator's travel; it keeps its own size when `keeps_size`.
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
    // Effects run once the page has the render, and never on the server.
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

/// The number of a part, from its key: the same key gives the same
/// number.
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

/// `value` as the inside of a double-quoted JavaScript string.
fn js_text(value: &str) -> String {
    let escaped = value.replace('\\', "\\\\");
    escaped.replace('"', "\\\"")
}

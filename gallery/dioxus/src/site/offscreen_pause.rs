//! Holds a region's looping animations while it is off screen, as
//! `app/_site/use-offscreen-pause.ts` does. With an observer on the page, the
//! browser runs a frame of main-thread work for every frame of a running
//! animation, on screen or not. So a region off screen holds its loops: the
//! CSS ones through `data-offscreen` (see `tailwind.css`), the scripted ones
//! by pausing them from the page script that watches the region.
//!
//! The region counts as on screen from 100px above the window to 100px below
//! it, as ndekoui's `useInView(ref, { margin: '100px 0px' })` sets it, and as
//! off screen until the observer first reports, as there too. Dioxus's own
//! `onvisible` shares one observer that takes no margin, so the region has a
//! page script of its own (`site/page_events.rs`).

use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;

use super::page_events::use_page_events;

/// Watches the region whose id it receives: sends whether it is on screen
/// each time that changes, pauses the endless scripted animations inside it
/// when it leaves, and plays again those still paused when it comes back. It
/// stops watching once it receives `null`, and ends at once when the page has
/// no such region.
const OFFSCREEN_WATCH: &str = r#"
const viewMargin = "100px 0px";
const hasCssAnimations = typeof CSSAnimation !== "undefined";
const isCssAnimation = (animation) =>
  hasCssAnimations && animation instanceof CSSAnimation;
const isScriptedLoop = (animation) => {
  if (isCssAnimation(animation)) {
    return false;
  }
  const timing = animation.effect?.getComputedTiming();
  const isEndless = timing?.iterations === Infinity;
  const isRunning = animation.playState === "running";
  return isEndless && isRunning;
};
const scriptedLoopsIn = (element) => {
  const canListAnimations = typeof element.getAnimations === "function";
  if (!canListAnimations) {
    return [];
  }
  const animations = element.getAnimations({ subtree: true });
  return animations.filter(isScriptedLoop);
};

const regionId = await dioxus.recv();
const region = document.getElementById(regionId);
let isInView = false;
let held = [];
const holdLoops = () => {
  held = scriptedLoopsIn(region);
  for (const animation of held) {
    animation.pause();
  }
};
const resumeHeld = () => {
  for (const animation of held) {
    const isStillHeld = animation.playState === "paused";
    if (isStillHeld) {
      animation.play();
    }
  }
  held = [];
};
const follow = (entries) => {
  const latest = entries.at(-1);
  const isOnScreen = latest.isIntersecting;
  if (isOnScreen === isInView) {
    return;
  }
  isInView = isOnScreen;
  dioxus.send(isInView);
  if (isInView) {
    resumeHeld();
  } else {
    holdLoops();
  }
};

if (region !== null) {
  holdLoops();
  const observer = new IntersectionObserver(follow, { rootMargin: viewMargin });
  observer.observe(region);
  await dioxus.recv();
  observer.disconnect();
}
"#;

/// Counts the regions watched, so each has an id of its own.
static NEXT_REGION_NUMBER: AtomicUsize = AtomicUsize::new(0);

pub fn next_region_id() -> String {
    let region_number = NEXT_REGION_NUMBER.fetch_add(1, Ordering::Relaxed);
    format!("ndekoui-region-{region_number}")
}

/// A region watched on the page.
pub struct OffscreenPause {
    /// The id the region takes, by which the page script finds it.
    pub region_id: String,
    /// Whether the region is on screen.
    pub is_in_view: Signal<bool>,
}

/// Watches whether the region that takes the returned id is on screen, and
/// holds its scripted loops while it is not.
pub fn use_offscreen_pause() -> OffscreenPause {
    let region_id = use_hook(next_region_id);
    let mut is_in_view = use_signal(|| false);
    let follow_view = move |is_on_screen: bool| is_in_view.set(is_on_screen);
    let watch = use_page_events(OFFSCREEN_WATCH, follow_view);
    // Effects run once the region is on the page, where the script finds it.
    let watched_id = region_id.clone();
    use_effect(move || {
        let _ = watch.send(watched_id.clone());
    });
    OffscreenPause {
        region_id,
        is_in_view,
    }
}

/// The attribute the stylesheet reads: present while the region is off
/// screen.
pub fn offscreen_attribute_of(is_in_view: bool) -> Option<&'static str> {
    if is_in_view {
        return None;
    }
    Some("")
}

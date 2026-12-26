use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;

use super::page_events::use_page_events;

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

static NEXT_REGION_NUMBER: AtomicUsize = AtomicUsize::new(0);

pub fn next_region_id() -> String {
    let region_number = NEXT_REGION_NUMBER.fetch_add(1, Ordering::Relaxed);
    format!("ndekoui-region-{region_number}")
}

pub struct OffscreenPause {
    pub region_id: String,
    pub is_in_view: Signal<bool>,
}

pub fn use_offscreen_pause() -> OffscreenPause {
    let region_id = use_hook(next_region_id);
    let mut is_in_view = use_signal(|| false);
    let follow_view = move |is_on_screen: bool| is_in_view.set(is_on_screen);
    let watch = use_page_events(OFFSCREEN_WATCH, follow_view);
    let watched_id = region_id.clone();
    use_effect(move || {
        let _ = watch.send(watched_id.clone());
    });
    OffscreenPause {
        region_id,
        is_in_view,
    }
}

pub fn offscreen_attribute_of(is_in_view: bool) -> Option<&'static str> {
    if is_in_view {
        return None;
    }
    Some("")
}

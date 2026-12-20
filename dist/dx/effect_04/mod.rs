use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ArrowRightIcon;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};

use self::parts::page::use_scene;
use self::parts::rounded::ROUNDED_JS;
use self::parts::use_hover::use_hover;

/// A place the demonstration runs the light from, in shares of the pill.
#[derive(Clone, Copy, PartialEq)]
struct Reach {
    across: f64,
    down: f64,
}

const PILL: &str = "group/pill bg-card hairline-ring ring-border hover:bg-foreground/[0.02] focus-visible:ring-ring/25 dark:bg-foreground/[0.04] dark:hover:bg-foreground/[0.06] relative inline-flex h-8 max-w-full items-center gap-2 rounded-full ps-3 pe-1 text-[13px] shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[background-color,scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-[3px] active:scale-[0.97]";

/// Where the body takes the rounding's code.
const ROUNDED_SLOT: &str = "__ROUNDED__";

/// The pill's light, run in the page. A conic sweep would crawl along the
/// long edges of a pill and leap round its ends; the light is a small soft
/// spot moved along the outline by a Web Animation on its transform, and a
/// mask keeps only the ring of the pill, so it shows as the edge lighting
/// up. It runs once the pointer comes within 120px, and again only after
/// the pointer went 160px away; it listens only while the pill shows in
/// the tab that is shown. A message `[across, down]` runs it from the side
/// nearest that point, in shares of the pill.
const PILL_SCRIPT: &str = r#"(pill) => {
  __ROUNDED__
  const light = pill.lastElementChild?.firstElementChild;
  if (!light) {
    return null;
  }
  const REACH_PX = 120;
  const REARM_PX = 160;
  const KEYFRAME_STEP_PX = 6;
  const SHORTEST_LAP_MS = 900;
  const LONGEST_LAP_MS = 1400;
  const LAP_MS_PER_PX = 1.9;
  const FADE_IN_SHARE = 0.08;
  const FADE_OUT_SHARE = 0.2;
  let lap = null;
  let isInView = false;
  let isShowing = false;
  let isArmed = true;
  function stadiumOf(width, height) {
    const shortSide = Math.min(width, height);
    const radius = shortSide / 2;
    const straight = Math.max(0, width - shortSide);
    const ends = 2 * Math.PI * radius;
    return { width, height, radius, straight, perimeter: 2 * straight + ends };
  }
  function pointOnCap(centreX, radius, angle) {
    return { x: centreX + Math.cos(angle) * radius, y: radius + Math.sin(angle) * radius };
  }
  function pointAlong(stadium, distance) {
    const { width, height, radius, straight, perimeter } = stadium;
    const capLength = Math.PI * radius;
    let left = ((distance % perimeter) + perimeter) % perimeter;
    if (left <= straight) {
      return { x: radius + left, y: 0 };
    }
    left -= straight;
    if (left <= capLength) {
      return pointOnCap(width - radius, radius, left / radius - Math.PI / 2);
    }
    left -= capLength;
    if (left <= straight) {
      return { x: width - radius - left, y: height };
    }
    left -= straight;
    return pointOnCap(radius, radius, left / radius + Math.PI / 2);
  }
  function distanceNearest(stadium, from) {
    const { width, radius, straight } = stadium;
    const capLength = Math.PI * radius;
    const isPastLeftEnd = from.x < radius;
    const isPastRightEnd = from.x > width - radius;
    if (!isPastLeftEnd && !isPastRightEnd) {
      if (from.y < radius) {
        return from.x - radius;
      }
      return straight + capLength + (width - radius - from.x);
    }
    if (isPastRightEnd) {
      const angle = Math.atan2(from.y - radius, from.x - (width - radius));
      return straight + (angle + Math.PI / 2) * radius;
    }
    let angle = Math.atan2(from.y - radius, from.x - radius);
    if (angle < 0) {
      angle += 2 * Math.PI;
    }
    return 2 * straight + capLength + (angle - Math.PI / 2) * radius;
  }
  function fadeAt(share) {
    if (share < FADE_IN_SHARE) {
      return share / FADE_IN_SHARE;
    }
    if (share > 1 - FADE_OUT_SHARE) {
      return (1 - share) / FADE_OUT_SHARE;
    }
    return 1;
  }
  function lapKeyframesOf(stadium, start) {
    const steps = Math.max(24, Math.ceil(stadium.perimeter / KEYFRAME_STEP_PX));
    const keyframes = [];
    for (let index = 0; index <= steps; index += 1) {
      const share = index / steps;
      const point = pointAlong(stadium, start + stadium.perimeter * share);
      const x = hundredthsOf(point.x);
      const y = hundredthsOf(point.y);
      keyframes.push({
        offset: share,
        transform: `translate(${x}px, ${y}px)`,
        opacity: hundredthsOf(fadeAt(share)),
      });
    }
    return keyframes;
  }
  function lapFrom(from) {
    if (!isShowing) {
      return;
    }
    lap?.cancel();
    const stadium = stadiumOf(pill.offsetWidth, pill.offsetHeight);
    const start = distanceNearest(stadium, from);
    const byLength = stadium.perimeter * LAP_MS_PER_PX;
    const duration = Math.min(LONGEST_LAP_MS, Math.max(SHORTEST_LAP_MS, byLength));
    lap = light.animate(lapKeyframesOf(stadium, start), {
      duration,
      easing: "cubic-bezier(0.45, 0, 0.2, 1)",
    });
  }
  function watchReach(event) {
    if (event.pointerType === "touch") {
      return;
    }
    const box = pill.getBoundingClientRect();
    const across = Math.max(box.left - event.clientX, 0, event.clientX - box.right);
    const down = Math.max(box.top - event.clientY, 0, event.clientY - box.bottom);
    const gap = Math.hypot(across, down);
    if (gap > REARM_PX) {
      isArmed = true;
      return;
    }
    if (gap > REACH_PX || !isArmed) {
      return;
    }
    isArmed = false;
    lapFrom({ x: event.clientX - box.left, y: event.clientY - box.top });
  }
  function report() {
    const isTabShown = document.visibilityState === "visible";
    const showing = isInView && isTabShown;
    if (showing === isShowing) {
      return;
    }
    isShowing = showing;
    if (showing) {
      isArmed = true;
      document.addEventListener("pointermove", watchReach, { passive: true });
      return;
    }
    document.removeEventListener("pointermove", watchReach);
    lap?.cancel();
    lap = null;
  }
  function follow(entries) {
    const latest = entries.at(-1);
    if (!latest) {
      return;
    }
    isInView = latest.isIntersecting;
    report();
  }
  function lapOnKeyboardFocus(event) {
    if (!event.target.matches(":focus-visible")) {
      return;
    }
    lapFrom({ x: 0, y: pill.offsetHeight / 2 });
  }
  const observer = new IntersectionObserver(follow);
  observer.observe(pill);
  document.addEventListener("visibilitychange", report);
  pill.addEventListener("focus", lapOnKeyboardFocus);
  return {
    stop() {
      observer.disconnect();
      document.removeEventListener("visibilitychange", report);
      document.removeEventListener("pointermove", watchReach);
      pill.removeEventListener("focus", lapOnKeyboardFocus);
      lap?.cancel();
    },
    receive([across, down]) {
      lapFrom({ x: across * pill.offsetWidth, y: down * pill.offsetHeight });
    },
  };
}"#;

/// Under reduced motion the pill never listens.
fn script_of(is_still: bool) -> Option<String> {
    if is_still {
        return None;
    }
    let script = PILL_SCRIPT.replace(ROUNDED_SLOT, ROUNDED_JS);
    Some(script)
}

/// Runs the light of an `AnnouncementPill` from outside, for a
/// demonstration: make one with `use_announcement_pill` and hand it to the
/// pill's `handle`.
#[derive(Clone, Copy, PartialEq)]
struct AnnouncementPillHandle {
    request: Signal<Option<Reach>>,
}

impl AnnouncementPillHandle {
    /// Runs the light once round the pill from the side nearest a point
    /// given in shares of the pill.
    fn reach(&self, across: f64, down: f64) {
        let asked = Reach { across, down };
        let mut request = self.request;
        request.set(Some(asked));
    }
}

/// A handle that runs the light of an `AnnouncementPill`.
fn use_announcement_pill() -> AnnouncementPillHandle {
    let request = use_signal(|| None);
    AnnouncementPillHandle { request }
}

/// The pill above a headline. When the pointer comes within 120px, or the
/// keyboard reaches it, a light runs once round its edge from the side the
/// pointer came from, then rests. It listens only while it is on screen and
/// the tab is shown, and never under reduced motion.
#[component]
fn AnnouncementPill(
    #[props(into)] href: String,
    /// The news, in a few words.
    #[props(into)]
    text: String,
    /// What pressing the pill does, said by the tag at its end: "Read the
    /// post".
    #[props(into)]
    action: String,
    /// Shows the arrow nudged as it is under the pointer, for a
    /// demonstration.
    #[props(default)]
    is_nudged: bool,
    /// Runs the light from outside, for a demonstration.
    handle: Option<AnnouncementPillHandle>,
    #[props(into)] class: Option<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_still = should_reduce_motion();
    let scene = use_scene(script_of(is_still));
    use_effect(move || {
        let Some(handle) = handle else {
            return;
        };
        let request = handle.request;
        let Some(reach) = request() else {
            return;
        };
        scene.send(&[reach.across, reach.down]);
    });
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[PILL, &caller_classes]);

    rsx! {
        a {
            href,
            "data-nudged": is_nudged.to_string(),
            class: classes,
            "data-ndekoui-effect": scene.mark(),
            onmounted: move |event| scene.on_mounted(event),
            span { class: "min-w-0 truncate", "{text}" }
            span { class: "bg-foreground/[0.06] inline-flex h-6 shrink-0 items-center gap-1 rounded-full ps-2.5 pe-2 text-xs font-medium",
                "{action}"
                ArrowRightIcon { class: "text-muted-foreground size-3.5 transition-transform duration-150 ease-(--ease-out-strong) group-hover/pill:translate-x-0.5 group-focus-visible/pill:translate-x-0.5 group-data-[nudged=true]/pill:translate-x-0.5" }
            }
            span {
                "aria-hidden": "true",
                class: "pointer-events-none absolute inset-0 overflow-hidden rounded-full p-[1.5px] [mask:linear-gradient(black,black)_content-box_exclude,linear-gradient(black,black)]",
                span { class: "absolute -top-6 -left-6 size-12 rounded-full bg-[radial-gradient(closest-side,var(--primary),transparent)] opacity-0" }
            }
        }
    }
}

/// An announcement pill above a headline, whose edge lights up as the
/// pointer comes near.
#[component]
pub fn Effect04() -> Element {
    let pill = use_announcement_pill();
    let mut is_nudged = use_signal(|| false);
    let hover = use_hover();
    let steps = vec![
        AutoplayStep::new(1200.0, move || pill.reach(0.14, 2.4)),
        AutoplayStep::new(1000.0, move || is_nudged.set(true)),
        AutoplayStep::new(1600.0, move || is_nudged.set(false)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(2200.0)
        .on_reset(move || is_nudged.set(false))
        .enabled(!hover.is_hovered());
    let autoplay = use_autoplay(steps, options);
    // A pointer on the piece only pauses the demonstration; once a person
    // took over, the arrow the demonstration nudged goes back.
    use_effect(move || {
        let is_autoplaying = autoplay.is_autoplaying();
        let is_hovered = hover.is_hovered();
        let nudged = is_nudged();
        let is_demo_stopped = !is_autoplaying && !is_hovered;
        if is_demo_stopped && nudged {
            is_nudged.set(false);
        }
    });

    rsx! {
        div {
            class: "flex w-full max-w-[22rem] flex-col items-center gap-4 text-center",
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            onpointerenter: move |event| hover.starts(event),
            onpointerleave: move |_| hover.ends(),
            AnnouncementPill {
                handle: pill,
                href: "#",
                text: "Shared inboxes are here",
                action: "Read the post",
                is_nudged: is_nudged(),
            }
            p { class: "text-xl leading-tight font-semibold text-balance",
                "Answer every customer from one inbox"
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

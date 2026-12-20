use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::serde::Serialize;

use self::parts::animate::{Scene, use_scene};
use self::parts::use_hover::use_hover;
use self::parts::use_play_while_seen::use_play_while_seen;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};

const DEFAULT_STRIPS: usize = 8;

/// Neighbouring strips overlap by this much, so no hairline of background
/// shows between them.
const SEAM_PX: f64 = 0.4;

/// Room on each side of a strip, so a shifted strip keeps its letters.
const SIDE_ROOM: &str = "-12%";

/// How far, in em, the strips next to the cut slide apart.
const CUT_EM: f64 = 0.12;

/// The outer strips reach past the line box, for accents and descenders.
const OUTER_ROOM: &str = "-0.35em";

/// How far from the cut, as a share of the height, a strip still slides.
const CUT_REACH: f64 = 0.42;

const ASSEMBLE_MS: f64 = 1050.0;

const ASSEMBLE_STAGGER_MS: f64 = 45.0;

const LEAVE_SHARE: f64 = 40.0;

const ENTER_SHARE: f64 = 64.0;

/// The point of the assembly where a strip that left comes back in from
/// the other side.
const TURN_OFFSET: f64 = 0.26;

const LEAVE_EASING: &str = "cubic-bezier(0.77, 0, 0.175, 1)";

const ENTER_EASING: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

const ROOT_CLASS: &str = "relative -mx-[0.15em] inline-block overflow-x-clip px-[0.15em]";

const SHIFT_CLASS: &str = "block transition-transform duration-[450ms] ease-(--ease-out-strong)";

/// `Math.round`: a half goes up, toward positive infinity.
fn js_round(value: f64) -> f64 {
    let lifted = value + 0.5;
    lifted.floor()
}

fn percent_of(share: f64) -> f64 {
    let scaled = share * 10000.0;
    let hundredths = js_round(scaled);
    hundredths / 100.0
}

fn band_edge_of(bands_before: usize, count: usize) -> String {
    if bands_before == 0 {
        return OUTER_ROOM.to_string();
    }
    let ratio = bands_before as f64 / count as f64;
    let share = percent_of(ratio);
    format!("calc({share}% - {SEAM_PX}px)")
}

fn band_of(index: usize, count: usize) -> String {
    let top = band_edge_of(index, count);
    let bands_below = count - 1 - index;
    let bottom = band_edge_of(bands_below, count);
    format!("clip-path:inset({top} {SIDE_ROOM} {bottom} {SIDE_ROOM})")
}

/// Even strips leave to the right, odd ones to the left.
fn travel_of(index: usize) -> f64 {
    if index.is_multiple_of(2) {
        return 1.0;
    }
    -1.0
}

fn assemble_keyframes_of(index: usize) -> String {
    let travel = travel_of(index);
    let leave_to = travel * LEAVE_SHARE;
    let enter_from = -travel * ENTER_SHARE;
    format!(
        "[{{\"offset\":0,\"transform\":\"translateX(0%)\",\"opacity\":1,\"easing\":\"{LEAVE_EASING}\"}},{{\"offset\":{TURN_OFFSET},\"transform\":\"translateX({leave_to}%)\",\"opacity\":0}},{{\"offset\":{TURN_OFFSET},\"transform\":\"translateX({enter_from}%)\",\"opacity\":0,\"easing\":\"{ENTER_EASING}\"}},{{\"offset\":1,\"transform\":\"translateX(0%)\",\"opacity\":1}}]"
    )
}

/// Cuts the word under the pointer and assembles the strips when told, in
/// the page: the strips near a cut slide apart, one frame at a time.
const SLICE_BODY: &str = r#"(root) => {
const keyframesByStrip = __KEYFRAMES__;
const strips = Array.from(root.querySelectorAll("[data-strip]"));
const shifts = Array.from(root.querySelectorAll("[data-strip-shift]"));
let assembling = [];
let pendingCut = null;
let frame = 0;
function shiftOf(index, count, cut) {
  if (cut === null) {
    return "translateX(0em)";
  }
  const centre = (index + 0.5) / count;
  const fromCut = centre - cut;
  const reach = Math.abs(fromCut) / __CUT_REACH__;
  const nearness = Math.max(0, 1 - reach);
  const pull = nearness * nearness;
  const side = Math.sign(fromCut);
  const shift = side * __CUT_EM__ * pull;
  const rounded = Math.round(shift * 1000) / 1000;
  return `translateX(${rounded}em)`;
}
function applyCut() {
  frame = 0;
  shifts.forEach((element, index) => {
    element.style.transform = shiftOf(index, shifts.length, pendingCut);
  });
}
function cutAt(share) {
  pendingCut = share;
  if (frame !== 0) {
    return;
  }
  frame = requestAnimationFrame(applyCut);
}
function stopAssembling() {
  for (const animation of assembling) {
    animation.cancel();
  }
  assembling = [];
}
function assemble() {
  stopAssembling();
  assembling = strips.map((strip, index) => {
    const delay = index * __STAGGER_MS__;
    const timing = { duration: __ASSEMBLE_MS__, delay };
    return strip.animate(keyframesByStrip[index], timing);
  });
}
function cutFromPointer(event) {
  if (event.pointerType === "touch") {
    return;
  }
  const box = root.getBoundingClientRect();
  if (box.height === 0) {
    return;
  }
  const offset = event.clientY - box.top;
  cutAt(offset / box.height);
}
function mend() {
  cutAt(null);
}
root.addEventListener("pointermove", cutFromPointer);
root.addEventListener("pointerleave", mend);
return {
  stop() {
    cancelAnimationFrame(frame);
    stopAssembling();
    root.removeEventListener("pointermove", cutFromPointer);
    root.removeEventListener("pointerleave", mend);
  },
  receive(message) {
    if (message === "assemble") {
      assemble();
      return;
    }
    if (message === "mend") {
      mend();
      return;
    }
    cutAt(message);
  },
};
}"#;

/// The messages the script knows besides a cut, which is a number.
const ASSEMBLE: &str = "assemble";

const MEND: &str = "mend";

/// The script runs only while the word plays: off screen, in a hidden tab
/// and under reduced motion the strips rest.
fn body_of(is_playing: bool, count: usize) -> Option<String> {
    if !is_playing {
        return None;
    }
    let keyframes: Vec<String> = (0..count).map(assemble_keyframes_of).collect();
    let keyframes = keyframes.join(",");
    let keyframes = format!("[{keyframes}]");
    let body = SLICE_BODY.replace("__KEYFRAMES__", &keyframes);
    let reach = CUT_REACH.to_string();
    let body = body.replace("__CUT_REACH__", &reach);
    let cut_em = CUT_EM.to_string();
    let body = body.replace("__CUT_EM__", &cut_em);
    let stagger = ASSEMBLE_STAGGER_MS.to_string();
    let body = body.replace("__STAGGER_MS__", &stagger);
    let duration = ASSEMBLE_MS.to_string();
    let body = body.replace("__ASSEMBLE_MS__", &duration);
    Some(body)
}

/// Drives a [`SliceText`] from outside, as a demonstration does: make it
/// with [`use_slice_text_handle`] and hand it to the text's `handle`.
#[derive(Clone, Copy, PartialEq)]
pub struct SliceTextHandle {
    scene: CopyValue<Option<Scene>>,
}

impl SliceTextHandle {
    /// The strips fly apart and settle back into the word.
    pub fn assemble(&self) {
        self.send(ASSEMBLE);
    }

    /// Cuts the word at `share` of its height: the strips near the cut
    /// slide apart.
    pub fn cut_at(&self, share: f64) {
        self.send(share);
    }

    /// Closes the cut.
    pub fn mend(&self) {
        self.send(MEND);
    }

    fn send(&self, message: impl Serialize) {
        let scene = *self.scene.peek();
        if let Some(scene) = scene {
            scene.send(message);
        }
    }

    fn connect(&self, scene: Scene) {
        let mut kept = self.scene;
        kept.set(Some(scene));
    }
}

/// A handle that drives nothing until a [`SliceText`] takes it.
fn use_slice_text_handle() -> SliceTextHandle {
    let scene = use_hook(|| CopyValue::new(None));
    SliceTextHandle { scene }
}

/// A word drawn in horizontal strips. Under the pointer the strips near it
/// slide apart, as if the word were cut there, and they close when the
/// pointer leaves; the strips can also fly apart and settle back into the
/// word. The real text sits underneath, so it reads and selects as one
/// word. Under reduced motion it stays whole.
#[component]
fn SliceText(
    text: &'static str,
    /// How many strips the word is cut into.
    #[props(default = DEFAULT_STRIPS)]
    strips: usize,
    handle: Option<SliceTextHandle>,
    #[props(into)] class: Option<String>,
) -> Element {
    let seen = use_play_while_seen();
    let count = strips.max(1);
    let body = body_of(seen.is_playing, count);
    let scene = use_scene(body);
    if let Some(handle) = handle {
        handle.connect(scene);
    }
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&[ROOT_CLASS, &caller_class]);
    rsx! {
        span {
            class: root_class,
            "data-ndekoui-seen": seen.mark(),
            "data-ndekoui-text-scene": scene.mark(),
            onmounted: move |event: MountedEvent| {
                seen.on_mounted(event.clone());
                scene.on_mounted(event);
            },
            span { class: "selection:bg-primary/20 text-transparent selection:text-transparent forced-colors:text-[color:CanvasText]",
                "{text}"
            }
            span {
                aria_hidden: "true",
                class: "pointer-events-none absolute inset-x-[0.15em] inset-y-0 select-none forced-colors:hidden",
                for index in 0..count {
                    span {
                        key: "{index}",
                        "data-strip": "",
                        style: band_of(index, count),
                        class: "absolute inset-0",
                        span { "data-strip-shift": "", class: SHIFT_CLASS, "{text}" }
                    }
                }
            }
        }
    }
}

/// Where the demonstration cuts the word, top to bottom.
const SWEEP: [f64; 6] = [0.18, 0.3, 0.42, 0.54, 0.66, 0.78];

const SWEEP_STEP_MS: f64 = 130.0;

fn demo_steps(slice: SliceTextHandle) -> Vec<AutoplayStep> {
    let mut steps = vec![
        AutoplayStep::new(1400.0, move || slice.assemble()),
        AutoplayStep::new(2200.0, move || slice.cut_at(0.06)),
    ];
    for share in SWEEP {
        let step = AutoplayStep::new(SWEEP_STEP_MS, move || slice.cut_at(share));
        steps.push(step);
    }
    steps.push(AutoplayStep::new(520.0, move || slice.mend()));
    steps
}

/// A word cut in strips that slide apart under the pointer. While nobody
/// takes over, the strips assemble, then a cut sweeps down the word.
#[component]
pub fn TextEffect02() -> Element {
    let slice = use_slice_text_handle();
    let hover = use_hover();
    let mut was_stopped = use_hook(|| CopyValue::new(false));
    let is_hovered = hover.is_hovered();
    let options = AutoplayOptions::new()
        .loop_after(1800.0)
        .on_reset(move || slice.mend())
        .enabled(!is_hovered);
    let autoplay = use_autoplay(demo_steps(slice), options);
    let is_idle = !autoplay.is_autoplaying();
    let is_demo_stopped = is_idle && !is_hovered;
    let has_changed = *was_stopped.peek() != is_demo_stopped;
    if has_changed {
        was_stopped.set(is_demo_stopped);
        if is_demo_stopped {
            slice.mend();
        }
    }
    rsx! {
        div {
            class: "@container flex w-full max-w-[34rem] justify-center",
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            onpointerenter: move |event| hover.starts(event),
            onpointerleave: move |_| hover.ends(),
            p { class: "text-[length:clamp(3.5rem,20cqw,7rem)] leading-none font-semibold",
                SliceText { handle: slice, text: "Sharp" }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

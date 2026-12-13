use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::use_prefers_reduced_motion;

/// The way the track runs.
#[allow(dead_code, reason = "an app slides its track one way or the other")]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum InfiniteSliderDirection {
    #[default]
    Horizontal,
    Vertical,
}

const DEFAULT_GAP: f64 = 16.0;

/// Pixels per second, when `speed` is not given.
const DEFAULT_SPEED: f64 = 100.0;

const ROOT_CLASS: &str = "overflow-hidden";

/// What tells the script the track goes away.
const CLOSE: &str = "close";

/// Measures the track as its size changes and loops it by one copy with
/// the Web Animations API, a loop lasting one second per pixel so that its
/// rate is the speed in pixels per second. The pointer (touch left out)
/// and the focus change the speed from where the track stands. Under
/// reduced motion the track holds at its start. The script runs in the
/// page, since Dioxus desktop and mobile run Rust outside the webview.
const PLAY: &str = r#"
await new Promise(requestAnimationFrame);
const track = document.querySelector(`[data-ndekoui-slider="__MARK__"]`);
if (!track) {
  return;
}
const gap = __GAP__;
const speed = __SPEED__;
const speedOnHover = __HOVER_SPEED__;
const reverse = __REVERSE__;
const reducesMotion = __REDUCED__;
let currentSpeed = speed;
let animation = null;
function stopLoop() {
  if (!animation) {
    return;
  }
  animation.cancel();
  animation = null;
}
function setSpeed(value) {
  if (!animation) {
    return;
  }
  animation.playbackRate = Math.max(value, 0);
}
function offset(value) {
  return { transform: `translate__AXIS__(${value}px)` };
}
function play(length) {
  stopLoop();
  const contentSize = length + gap;
  const half = contentSize / 2;
  let from = 0;
  let to = -half;
  if (reverse) {
    from = -half;
    to = 0;
  }
  if (reducesMotion) {
    animation = track.animate([offset(from)], { duration: 0, fill: 'forwards' });
    return;
  }
  const distance = Math.abs(to - from);
  const duration = distance * 1000;
  animation = track.animate([offset(from), offset(to)], { duration, iterations: Infinity });
  setSpeed(currentSpeed);
}
function slowDown() {
  if (speedOnHover === null) {
    return;
  }
  currentSpeed = speedOnHover;
  setSpeed(currentSpeed);
}
function resume() {
  if (speedOnHover === null) {
    return;
  }
  currentSpeed = speed;
  setSpeed(currentSpeed);
}
function enter(event) {
  if (event.pointerType === 'touch') {
    return;
  }
  slowDown();
}
function leave(event) {
  if (event.pointerType === 'touch') {
    return;
  }
  resume();
}
function follow(entries) {
  const latest = entries.at(-1);
  if (!latest) {
    return;
  }
  const box = latest.borderBoxSize[0];
  play(box.__SIDE__);
}
const observer = new ResizeObserver(follow);
observer.observe(track);
track.addEventListener('pointerenter', enter);
track.addEventListener('pointerleave', leave);
track.addEventListener('focusin', slowDown);
track.addEventListener('focusout', resume);
await dioxus.recv();
observer.disconnect();
track.removeEventListener('pointerenter', enter);
track.removeEventListener('pointerleave', leave);
track.removeEventListener('focusin', slowDown);
track.removeEventListener('focusout', resume);
stopLoop();
"#;

/// The number of the next track.
static NEXT_SLIDER: AtomicU64 = AtomicU64::new(0);

/// What the script plays: it starts again when any of it changes.
#[derive(Clone, Copy, PartialEq)]
struct SliderPlan {
    gap: f64,
    speed: f64,
    speed_on_hover: Option<f64>,
    is_horizontal: bool,
    reverse: bool,
    reduces_motion: bool,
}

fn next_slider_number() -> u64 {
    NEXT_SLIDER.fetch_add(1, Ordering::Relaxed)
}

fn axis_of(is_horizontal: bool) -> &'static str {
    if is_horizontal {
        return "X";
    }
    "Y"
}

/// The side of the track's box that one loop covers.
fn side_of(is_horizontal: bool) -> &'static str {
    if is_horizontal {
        return "inlineSize";
    }
    "blockSize"
}

fn flex_direction_of(is_horizontal: bool) -> &'static str {
    if is_horizontal {
        return "row";
    }
    "column"
}

fn hover_speed_text_of(speed_on_hover: Option<f64>) -> String {
    let Some(speed) = speed_on_hover else {
        return "null".to_string();
    };
    speed.to_string()
}

fn script_of(number: u64, plan: SliderPlan) -> String {
    let mark = number.to_string();
    let gap = plan.gap.to_string();
    let speed = plan.speed.to_string();
    let hover_speed = hover_speed_text_of(plan.speed_on_hover);
    let reverse = plan.reverse.to_string();
    let reduces_motion = plan.reduces_motion.to_string();
    let axis = axis_of(plan.is_horizontal);
    let side = side_of(plan.is_horizontal);
    let source = PLAY.replace("__MARK__", &mark);
    let source = source.replace("__GAP__", &gap);
    let source = source.replace("__SPEED__", &speed);
    let source = source.replace("__HOVER_SPEED__", &hover_speed);
    let source = source.replace("__REVERSE__", &reverse);
    let source = source.replace("__REDUCED__", &reduces_motion);
    let source = source.replace("__AXIS__", axis);
    source.replace("__SIDE__", side)
}

/// Stops the script the track runs, if any.
fn stop(mut script: CopyValue<Option<Eval>>) {
    let Ok(mut kept) = script.try_write() else {
        return;
    };
    let running = kept.take();
    let Some(running) = running else {
        return;
    };
    let _ = running.send(CLOSE);
}

/// The track's style as motion writes it at rest: the script moves it.
fn track_style_of(gap: f64, is_horizontal: bool) -> String {
    let flex_direction = flex_direction_of(is_horizontal);
    format!("gap:{gap}px;flex-direction:{flex_direction};transform:none")
}

/// The value of the track's mark, once it has mounted, so the server render
/// matches React's.
fn mark_of(number: u64, has_mounted: bool) -> Option<String> {
    if !has_mounted {
        return None;
    }
    Some(number.to_string())
}

/// A track that loops its content without end: the content shows twice in
/// a row and slides by one copy, then starts again, at `speed` pixels per
/// second. With `speed_on_hover`, the track takes that speed under the
/// pointer or the focus, from where it stands. Under reduced motion it
/// stays still.
#[component]
pub fn InfiniteSlider(
    children: Element,
    /// The space between two items, in pixels.
    #[props(default = DEFAULT_GAP)]
    gap: f64,
    /// How fast the track runs, in pixels per second.
    #[props(default = DEFAULT_SPEED)]
    speed: f64,
    /// How fast the track runs under the pointer or the focus.
    speed_on_hover: Option<f64>,
    #[props(default)] direction: InfiniteSliderDirection,
    /// Runs the track the other way.
    #[props(default)]
    reverse: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let number = use_hook(next_slider_number);
    let mut is_mounted = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut script = use_hook(|| CopyValue::new(None::<Eval>));
    let mut played = use_hook(|| CopyValue::new(None::<SliderPlan>));
    use_drop(move || stop(script));
    let is_horizontal = direction == InfiniteSliderDirection::Horizontal;
    let plan = SliderPlan {
        gap,
        speed,
        speed_on_hover,
        is_horizontal,
        reverse,
        reduces_motion: should_reduce_motion(),
    };
    let has_mounted = is_mounted();
    let is_new_plan = *played.peek() != Some(plan);
    // Nothing plays on the server: the track has not mounted there.
    let starts = has_mounted && is_new_plan;
    if starts {
        played.set(Some(plan));
        stop(script);
        let source = script_of(number, plan);
        let started = document::eval(&source);
        script.set(Some(started));
    }
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&[ROOT_CLASS, &caller_class]);
    let track_style = track_style_of(gap, is_horizontal);
    let mark = mark_of(number, has_mounted);

    rsx! {
        div { class: root_class,
            div {
                class: "flex w-max",
                style: track_style,
                "data-ndekoui-slider": mark,
                onmounted: move |_| is_mounted.set(true),
                {children.clone()}
                {children}
            }
        }
    }
}

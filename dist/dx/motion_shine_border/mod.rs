use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::use_page_script;
use ndekoui_dioxus::use_prefers_reduced_motion;

/// What sends the light across the border.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShineTrigger {
    /// Again and again, with a rest in between.
    #[default]
    Loop,
    /// The mouse coming over the element around it, or its keyboard focus.
    Hover,
}

const MS_PER_SECOND: f64 = 1000.0;

const FRAME_CLASS: &str =
    "text-primary pointer-events-none absolute overflow-hidden rounded-[inherit]";

const BAND_CLASS: &str = "absolute inset-y-0 left-0 w-2/5 bg-[linear-gradient(110deg,transparent_25%,currentColor_50%,transparent_75%)]";

/// Sends the light across the border: in a loop, a sweep then a rest off
/// the border, or once each time the mouse or the keyboard reaches the
/// element around it.
const SHINE: &str = r#"
const isStill = __REDUCED__;
const isLooping = __LOOPS__;
const sweepMs = __SWEEP__;
const restMs = __REST__;
const easing = 'cubic-bezier(0.77, 0, 0.175, 1)';
const before = 'translateX(-100%)';
const after = 'translateX(250%)';
const band = element.firstElementChild;
const owner = element.parentElement;
let sweeping = null;
function loop() {
  const cycleMs = sweepMs + restMs;
  const keyframes = [
    { transform: before, offset: 0, easing },
    { transform: after, offset: sweepMs / cycleMs },
    { transform: after, offset: 1 },
  ];
  sweeping = band.animate(keyframes, { duration: cycleMs, iterations: Infinity });
}
function sweep() {
  if (sweeping?.playState === 'running') {
    return;
  }
  const keyframes = [{ transform: before }, { transform: after }];
  sweeping = band.animate(keyframes, { duration: sweepMs, easing });
}
function sweepForMouse(event) {
  if (event.pointerType === 'mouse') {
    sweep();
  }
}
function sweepForKeyboard(event) {
  if (event.target.matches(':focus-visible')) {
    sweep();
  }
}
if (!isStill && isLooping) {
  loop();
}
if (!isStill && !isLooping && owner) {
  listen(owner, 'pointerenter', sweepForMouse);
  listen(owner, 'focusin', sweepForKeyboard);
}
onClose(() => sweeping?.cancel());
"#;

fn frame_style_of(width: f64) -> String {
    format!(
        "inset:calc(var(--hairline, 1px) * -1);padding:{width}px;mask:linear-gradient(black, black) content-box exclude, linear-gradient(black, black);-webkit-mask:linear-gradient(black, black) content-box xor, linear-gradient(black, black)"
    )
}

fn script_of(trigger: ShineTrigger, sweep_ms: f64, rest_ms: f64, reduces_motion: bool) -> String {
    let is_looping = trigger == ShineTrigger::Loop;
    let source = SHINE.replace("__REDUCED__", &reduces_motion.to_string());
    let source = source.replace("__LOOPS__", &is_looping.to_string());
    let source = source.replace("__SWEEP__", &sweep_ms.to_string());
    source.replace("__REST__", &rest_ms.to_string())
}

/// A light that sweeps across the border of the element around it, which
/// must be positioned: again and again, or when the mouse or the keyboard
/// reaches it. Under reduced motion it stays off.
#[component]
pub fn ShineBorder(
    /// What sends the light across.
    #[props(default)]
    trigger: ShineTrigger,
    /// One sweep, in seconds.
    #[props(default = 1.4)]
    duration: f64,
    /// The rest between two sweeps of a loop, in seconds.
    #[props(default = 4.0)]
    interval: f64,
    /// The border's width, in pixels.
    #[props(default = 1.0)]
    width: f64,
    /// Classes for the light: `text-*` sets its colour.
    #[props(into)]
    class: Option<String>,
) -> Element {
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let sweep_ms = duration * MS_PER_SECOND;
    let rest_ms = interval * MS_PER_SECOND;
    let source = script_of(trigger, sweep_ms, rest_ms, prefers_reduced_motion());
    let page = use_page_script(&source, |_: bool| {});
    let caller_class = class.unwrap_or_default();
    let frame_class = cn(&[FRAME_CLASS, &caller_class]);

    rsx! {
        span {
            "aria-hidden": "true",
            style: frame_style_of(width),
            class: frame_class,
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
            span { style: "transform:translateX(-100%)", class: BAND_CLASS }
        }
    }
}

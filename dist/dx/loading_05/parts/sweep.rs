use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::use_prefers_reduced_motion;

const BLOCK_BASE: &str = "relative block overflow-hidden rounded-md [--sweep-light:color-mix(in_oklab,var(--card)_85%,transparent)] dark:[--sweep-light:color-mix(in_oklab,var(--foreground)_10%,transparent)]";

const BAND: &str = "pointer-events-none absolute inset-y-0 left-0 w-[280px] bg-[linear-gradient(90deg,transparent,var(--sweep-light),transparent)]";

const MARK_SLOT: &str = "__MARK__";

const CLOSE: &str = "close";

const RUN_SWEEP: &str = r#"
const BAND_WIDTH_PX = 280;
const SPEED_PX_PER_MS = 0.7;
const PASS_SHARE = 0.72;
await new Promise((resolve) => requestAnimationFrame(resolve));
const band = document.querySelector('[data-ndekoui-sweep="__MARK__"]');
const block = band?.parentElement;
let animation;
function restart() {
  animation?.cancel();
  const { left } = block.getBoundingClientRect();
  const width = window.innerWidth;
  const start = -BAND_WIDTH_PX - left;
  const end = width - left;
  const keyframes = [
    { translate: `${start}px 0`, offset: 0 },
    { translate: `${end}px 0`, offset: PASS_SHARE },
    { translate: `${end}px 0`, offset: 1 },
  ];
  const travel = width + BAND_WIDTH_PX;
  const passMs = travel / SPEED_PX_PER_MS;
  const duration = Math.round(passMs / PASS_SHARE);
  animation = band.animate(keyframes, { duration, iterations: Infinity });
  animation.startTime = 0;
}
let observer;
if (band && block) {
  restart();
  observer = new ResizeObserver(restart);
  observer.observe(block);
  window.addEventListener("resize", restart);
}
await dioxus.recv();
animation?.cancel();
observer?.disconnect();
window.removeEventListener("resize", restart);
"#;

static NEXT_BAND: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SweepLight {
    Sweeping,
    #[default]
    Still,
}

#[derive(Clone, Copy)]
struct SweepContext(Memo<SweepLight>);

fn tint_of(light: SweepLight) -> &'static str {
    match light {
        SweepLight::Sweeping => "bg-foreground/[0.06]",
        SweepLight::Still => "bg-foreground/[0.08]",
    }
}

fn light_of(is_sweeping: bool) -> SweepLight {
    if is_sweeping {
        return SweepLight::Sweeping;
    }
    SweepLight::Still
}

fn mark_of(has_mounted: bool, number: u64) -> Option<String> {
    if !has_mounted {
        return None;
    }
    let value = number.to_string();
    Some(value)
}

fn next_band_number() -> u64 {
    NEXT_BAND.fetch_add(1, Ordering::Relaxed)
}

#[component]
fn SweepBand() -> Element {
    let number = use_hook(next_band_number);
    let mut is_mounted = use_signal(|| false);
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    use_effect(move || {
        let has_mounted = is_mounted();
        if !has_mounted {
            return;
        }
        let is_running = script.peek().is_some();
        if is_running {
            return;
        }
        let mark = number.to_string();
        let source = RUN_SWEEP.replace(MARK_SLOT, &mark);
        let started = document::eval(&source);
        let mut stored = script;
        stored.set(Some(started));
    });
    use_drop(move || {
        let held = script.try_peek();
        let Ok(held) = held else {
            return;
        };
        let Some(held) = *held else {
            return;
        };
        let _ = held.send(CLOSE);
    });
    let mark = mark_of(is_mounted(), number);
    rsx! {
        span {
            "aria-hidden": "true",
            class: BAND,
            "data-ndekoui-sweep": mark,
            onmounted: move |_| is_mounted.set(true),
        }
    }
}

#[component]
pub fn SweepScope(is_active: bool, children: Element) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let light = use_memo(use_reactive((&is_active,), move |(is_active,)| {
        let still = should_reduce_motion();
        let is_sweeping = is_active && !still;
        light_of(is_sweeping)
    }));
    use_context_provider(|| SweepContext(light));
    children
}

#[component]
pub fn SweepBlock(#[props(into)] class: Option<String>) -> Element {
    let given = try_use_context::<SweepContext>();
    let light = given.map(|context| (context.0)());
    let light = light.unwrap_or_default();
    let is_sweeping = light == SweepLight::Sweeping;
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[BLOCK_BASE, tint_of(light), &caller_classes]);
    rsx! {
        span {
            "data-slot": "sweep-block",
            "aria-hidden": "true",
            class: classes,
            if is_sweeping {
                SweepBand {}
            }
        }
    }
}

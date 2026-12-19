use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::use_prefers_reduced_motion;

/// Where a script takes the mark of the element it plays.
const MARK_SLOT: &str = "__MARK__";

/// Sweeps the marked band across its bar, forever at an even pace, until it
/// is told to stop.
const SWEEP: &str = r#"
const band = document.querySelector(`[data-ndekoui-shimmer="__MARK__"]`);
const sweep = [{ transform: "translateX(-100%)" }, { transform: "translateX(200%)" }];
const animation = band?.animate?.(sweep, { duration: 1100, iterations: Infinity, easing: "linear" });
await dioxus.recv();
animation?.cancel();
"#;

/// Settles the marked value from a little larger and faded, once.
const SETTLE: &str = r#"
const value = document.querySelector(`[data-ndekoui-landing="__MARK__"]`);
const keyframes = [{ opacity: 0, transform: "scale(1.04)" }, { opacity: 1, transform: "scale(1)" }];
value?.animate?.(keyframes, { duration: 280, easing: "cubic-bezier(0.23, 1, 0.32, 1)" });
"#;

/// Fades the marked value in, once.
const FADE: &str = r#"
const value = document.querySelector(`[data-ndekoui-landing="__MARK__"]`);
const keyframes = [{ opacity: 0 }, { opacity: 1 }];
value?.animate?.(keyframes, { duration: 200, easing: "cubic-bezier(0.23, 1, 0.32, 1)" });
"#;

const BAR: &str = "bg-foreground/[0.07] relative block h-3 overflow-hidden rounded-full";

const BAND: &str = "via-foreground/10 absolute inset-y-0 start-0 w-1/2 bg-linear-to-r from-transparent to-transparent";

/// The number of the next marked element.
static NEXT_MARK: AtomicU64 = AtomicU64::new(0);

fn next_mark() -> String {
    let number = NEXT_MARK.fetch_add(1, Ordering::Relaxed);
    number.to_string()
}

/// Tells the sweep script to stop its band.
fn stop(mut script: CopyValue<Option<Eval>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(true);
}

fn sweeps_of(is_active: bool, should_reduce_motion: bool) -> bool {
    if should_reduce_motion {
        return false;
    }
    is_active
}

/// A bar where a value is being fetched, crossed by a light band. Off
/// screen, or under reduced motion, the band stays still.
#[component]
pub fn ShimmerBar(is_active: bool, class: &'static str) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mark = use_hook(next_mark);
    let mut script = use_hook(|| CopyValue::new(None::<Eval>));
    let reduces = should_reduce_motion();
    let source = SWEEP.replace(MARK_SLOT, &mark);
    // Effects run once the page has the render, and never on the server.
    let start = use_reactive((&is_active, &reduces), move |(is_active, reduces)| {
        stop(script);
        let sweeps = sweeps_of(is_active, reduces);
        if !sweeps {
            return;
        }
        let running = document::eval(&source);
        script.set(Some(running));
    });
    use_effect(start);
    use_drop(move || stop(script));
    let classes = cn(&[BAR, class]);
    rsx! {
        span { "aria-hidden": "true", class: classes,
            span { class: BAND, "data-ndekoui-shimmer": mark }
        }
    }
}

fn land_script_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return FADE;
    }
    SETTLE
}

/// A value the agent found. The one that has just arrived settles in as it
/// mounts; a value that was there already is simply drawn, as motion reads
/// `initial` only once.
#[component]
pub fn LandedValue(is_landing: bool, children: Element) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mark = use_hook(next_mark);
    let was_landing = use_hook(|| is_landing);
    let held_mark = mark.clone();
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        if !was_landing {
            return;
        }
        let reduces = *should_reduce_motion.peek();
        let script = land_script_of(reduces);
        let source = script.replace(MARK_SLOT, &held_mark);
        let _ = document::eval(&source);
    });
    rsx! {
        span { class: "inline-block origin-left", "data-ndekoui-landing": mark, {children} }
    }
}

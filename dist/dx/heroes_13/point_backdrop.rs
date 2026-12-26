use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::use_prefers_reduced_motion;

use super::canvas_stage::CANVAS_STAGE_JS;
use super::point_field::POINT_FIELD_JS;
use super::point_shapes::POINT_SHAPES_JS;

const MARK_SLOT: &str = "__MARK__";

const BODY_SLOT: &str = "__BODY__";

const CLOSE: &str = "close";

const RUN: &str = r#"
await new Promise(requestAnimationFrame);
const canvas = document.querySelector(`[data-ndekoui-points="__MARK__"]`);
if (!canvas) {
  return;
}
const stop = (__BODY__)(canvas);
for (;;) {
  const message = await dioxus.recv();
  if (message === "close") {
    break;
  }
}
stop();
"#;

const BODY: &str = r#"(canvas) => {
__STAGE__
__SHAPES__
__FIELD__
const scene = createPointScene(__STOPS__);
const stage = mountStage(canvas, scene, { isStill: __STILL__ });
return () => stage?.dispose();
}"#;

static NEXT_BACKDROP: AtomicU64 = AtomicU64::new(0);

fn next_backdrop_number() -> u64 {
    NEXT_BACKDROP.fetch_add(1, Ordering::Relaxed)
}

fn body_of(stops: &str, is_still: bool) -> String {
    let is_still = is_still.to_string();
    let body = BODY.replace("__STILL__", &is_still);
    let body = body.replace("__STOPS__", stops);
    let body = body.replace("__STAGE__", CANVAS_STAGE_JS);
    let body = body.replace("__SHAPES__", POINT_SHAPES_JS);
    body.replace("__FIELD__", POINT_FIELD_JS)
}

fn close(running: CopyValue<Option<(bool, Eval)>>) {
    let mut running = running;
    let taken = running.try_write();
    let Ok(mut taken) = taken else {
        return;
    };
    let stopped = taken.take();
    drop(taken);
    let Some((_, script)) = stopped else {
        return;
    };
    let _ = script.send(CLOSE);
}

fn follow(running: CopyValue<Option<(bool, Eval)>>, number: u64, stops: &str, is_still: bool) {
    let last = running.peek();
    let last_still = (*last).as_ref().map(|(still, _)| *still);
    drop(last);
    let is_same = last_still == Some(is_still);
    if is_same {
        return;
    }
    close(running);
    let mark = number.to_string();
    let body = body_of(stops, is_still);
    let script = RUN.replace(MARK_SLOT, &mark);
    let script = script.replace(BODY_SLOT, &body);
    let started = document::eval(&script);
    let mut running = running;
    running.set(Some((is_still, started)));
}

#[component]
pub fn PointBackdrop(stops: &'static str) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let number = use_hook(next_backdrop_number);
    let mut is_mounted = use_signal(|| false);
    let running = use_hook(|| CopyValue::new(None::<(bool, Eval)>));
    use_drop(move || close(running));
    let has_mounted = is_mounted();
    let is_still = should_reduce_motion();
    if has_mounted {
        follow(running, number, stops, is_still);
    }
    let mark = has_mounted.then(|| number.to_string());

    rsx! {
        canvas {
            aria_hidden: "true",
            style: "color:var(--primary)",
            class: "decoration-foreground pointer-events-none fixed inset-0 z-0 size-full",
            "data-ndekoui-points": mark,
            onmounted: move |_| is_mounted.set(true),
        }
    }
}

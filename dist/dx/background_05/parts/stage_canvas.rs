use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use super::loops::{Scene, use_scene};
use super::stage::stage_js;

const CANVAS_CLASS: &str = "decoration-foreground pointer-events-none absolute inset-0 size-full";

const HUE: &str = "hue";

const STAGE_BODY: &str = r#"(canvas) => {
__HELPERS__
let stage = null;
const scene = (() => {
__SCENE__
})();
stage = mountStage(canvas, scene, { isStill: __STILL__, isInteractive: __INTERACTIVE__ });
return {
  stop() {
    stage?.dispose();
    scene.dispose?.();
  },
  receive([name, value]) {
    if (name === "hue") {
      canvas.style.color = value;
      stage?.reink();
      return;
    }
    scene[name]?.(value);
    stage?.refresh();
  },
};
}"#;

fn body_of(scene: &str, is_still: bool, is_interactive: bool) -> String {
    let helpers = stage_js();
    let is_still = is_still.to_string();
    let is_interactive = is_interactive.to_string();
    let body = STAGE_BODY.replace("__STILL__", &is_still);
    let body = body.replace("__INTERACTIVE__", &is_interactive);
    let body = body.replace("__HELPERS__", &helpers);
    body.replace("__SCENE__", scene)
}

#[derive(Clone, Copy, PartialEq)]
pub struct StageHandle {
    scene: CopyValue<Option<Scene>>,
}

impl StageHandle {
    pub fn tell(&self, name: &str, value: &str) {
        let scene = *self.scene.peek();
        if let Some(scene) = scene {
            scene.tell(name, value);
        }
    }
}

pub fn use_stage_handle() -> StageHandle {
    let scene = use_hook(|| CopyValue::new(None));
    StageHandle { scene }
}

#[derive(Default)]
struct Told {
    body: String,
    calls: Vec<(String, String)>,
}

fn was_told(calls: &[(String, String)], name: &str, value: &str) -> bool {
    calls
        .iter()
        .any(|(told_name, told_value)| told_name == name && told_value == value)
}

fn record(calls: &mut Vec<(String, String)>, name: &str, value: &str) {
    calls.retain(|(told_name, _)| told_name != name);
    let call = (name.to_string(), value.to_string());
    calls.push(call);
}

fn make_calls(stage: Scene, told: CopyValue<Told>, body: &str, calls: &[(&str, String)]) {
    let has_mounted = stage.has_mounted();
    if !has_mounted {
        return;
    }
    let mut told = told;
    let mut kept = told.write();
    let is_new_script = kept.body != body;
    if is_new_script {
        kept.body = body.to_string();
        kept.calls.clear();
    }
    for (name, value) in calls {
        let is_told = was_told(&kept.calls, name, value);
        if is_told {
            continue;
        }
        stage.tell(name, value);
        record(&mut kept.calls, name, value);
    }
}

#[component]
pub fn StageCanvas(
    scene: String,
    #[props(into)] hue: String,
    #[props(default)] is_interactive: bool,
    #[props(into)] class: Option<String>,
    #[props(default)] calls: Vec<(&'static str, String)>,
    handle: Option<StageHandle>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_still = should_reduce_motion();
    let body = body_of(&scene, is_still, is_interactive);
    let stage = use_scene(Some(body.clone()));
    if let Some(handle) = handle {
        let mut kept = handle.scene;
        let is_kept = *kept.peek() == Some(stage);
        if !is_kept {
            kept.set(Some(stage));
        }
    }
    let told = use_hook(|| CopyValue::new(Told::default()));
    let mut made = vec![(HUE, hue.clone())];
    made.extend(calls);
    make_calls(stage, told, &body, &made);
    let first_hue = hue;
    let canvas_style = use_hook(move || format!("color:{first_hue}"));
    let caller_class = class.unwrap_or_default();
    let canvas_class = cn(&[CANVAS_CLASS, &caller_class]);
    rsx! {
        canvas {
            aria_hidden: "true",
            style: canvas_style,
            class: canvas_class,
            "data-ndekoui-scene": stage.mark(),
            onmounted: move |event| stage.on_mounted(event),
        }
    }
}

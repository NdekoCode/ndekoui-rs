use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use super::loops::{Scene, use_scene};
use super::stage::stage_js;

const CANVAS_CLASS: &str = "decoration-foreground pointer-events-none absolute inset-0 size-full";

/// The message that sets the hue of the canvas.
const HUE: &str = "hue";

/// Builds the scene the item's script gives back and puts it on the
/// canvas, as React's effect mounts the stage. A `["hue", hue]` message
/// puts the hue on the canvas, where Dioxus may not have written it yet,
/// and reinks the stage; any other `[name, value]` calls the scene's
/// method `name` with `value` and refreshes the stage, as React's effects
/// do.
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

/// What reaches the stage of a canvas from outside it, as React's
/// imperative handle.
#[derive(Clone, Copy, PartialEq)]
pub struct StageHandle {
    scene: CopyValue<Option<Scene>>,
}

impl StageHandle {
    /// Calls the scene's method `name` with `value`, then refreshes the
    /// stage. Nothing is called before the canvas is on the page.
    pub fn tell(&self, name: &str, value: &str) {
        let scene = *self.scene.peek();
        if let Some(scene) = scene {
            scene.tell(name, value);
        }
    }
}

/// A handle for a stage canvas, kept for the life of the component.
pub fn use_stage_handle() -> StageHandle {
    let scene = use_hook(|| CopyValue::new(None));
    StageHandle { scene }
}

/// The script the calls were last made to, and the calls made to it.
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

/// Makes each call the script has not had with this value yet. A new
/// script has had none.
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

/// The one canvas of a background. It fills its parent, lets every pointer
/// event through and is hidden from assistive technology, since it is
/// decoration. A canvas cannot take a colour from a class: the hue rides on
/// its `color` and the neutral of lines on `decoration-foreground`, and the
/// stage reads both from the computed style. No transition may sit on
/// those two, or the stage would read a colour halfway through it. The
/// stage runs in the page, since Dioxus desktop and mobile run Rust outside
/// the webview.
#[component]
pub fn StageCanvas(
    /// JavaScript that builds the scene and gives it back. A new script
    /// mounts a new stage, as a new scene does in React.
    scene: String,
    #[props(into)] hue: String,
    #[props(default)] is_interactive: bool,
    #[props(into)] class: Option<String>,
    /// Scene methods and the text each takes. Each is called once the
    /// stage runs, again on a new stage, and whenever its text changes,
    /// as React's effects call them.
    #[props(default)]
    calls: Vec<(&'static str, String)>,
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

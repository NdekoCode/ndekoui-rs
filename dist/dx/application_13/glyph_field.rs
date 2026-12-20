use dioxus::prelude::*;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::application_13::parts::loops::{Scene, use_scene};

use super::glyph_engine::GLYPH_ENGINE_JS;
use super::glyph_paint::GLYPH_PAINT_JS;
use super::session::Point;

/// Builds the engine on the canvas and takes the page's messages:
/// `["live", "true"]`, `["aim", "x,y"]` or `["aim", ""]`, and
/// `["ripple", ""]`.
const FIELD_JS: &str = r#"
const host = canvas.parentElement;
if (!host) {
  return null;
}
const engine = createGlyphField(canvas, host);
if (!engine) {
  return null;
}
function pointOf(value) {
  if (value === "") {
    return null;
  }
  const [x, y] = value.split(",").map(Number);
  return { x, y };
}
function receive([name, value]) {
  if (name === "live") {
    engine.setLive(value === "true");
    return;
  }
  if (name === "aim") {
    engine.aimDemo(pointOf(value));
    return;
  }
  if (name === "ripple") {
    engine.rippleDemo();
  }
}
return { stop: () => engine.dispose(), receive };
"#;

const LIVE: &str = "live";

const AIM: &str = "aim";

const RIPPLE: &str = "ripple";

/// What the script was last told, so a render tells it only what changed.
#[derive(Clone, Copy, Default, PartialEq)]
struct Told {
    is_live: Option<bool>,
    lens: Option<Option<Point>>,
}

fn body_of() -> String {
    format!("(canvas) => {{\n{GLYPH_PAINT_JS}\n{GLYPH_ENGINE_JS}\n{FIELD_JS}\n}}")
}

fn aim_value_of(point: Option<Point>) -> String {
    let Some(point) = point else {
        return String::new();
    };
    format!("{},{}", point.x, point.y)
}

/// Tells the script the live state, then the aim, as React's effects run
/// in that order, each only when it changed.
fn tell_changes(scene: Scene, mut told: CopyValue<Told>, is_live: bool, lens: Option<Point>) {
    let has_mounted = scene.has_mounted();
    if !has_mounted {
        return;
    }
    let last = *told.peek();
    let is_live_told = last.is_live == Some(is_live);
    if !is_live_told {
        let value = is_live.to_string();
        scene.tell(LIVE, &value);
    }
    let is_lens_told = last.lens == Some(lens);
    if !is_lens_told {
        let value = aim_value_of(lens);
        scene.tell(AIM, &value);
    }
    let next = Told {
        is_live: Some(is_live),
        lens: Some(lens),
    };
    told.set(next);
}

/// The field of glyphs behind the content of the element that holds it. It
/// takes its colour and its mono face from the classes of the canvas,
/// draws only while it is in view, and holds one still frame under reduced
/// motion. It is decoration: nothing in it is read aloud. It draws in the
/// page, since Dioxus desktop and mobile run Rust outside the webview.
#[component]
pub fn GlyphField(is_active: bool, demo_lens: Option<Point>, demo_ripples: u32) -> Element {
    let body = use_hook(body_of);
    let scene = use_scene(Some(body));
    let told = use_hook(|| CopyValue::new(Told::default()));
    let mut seen_ripples = use_hook(|| CopyValue::new(demo_ripples));
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_still = should_reduce_motion();
    let is_live = is_active && !is_still;
    tell_changes(scene, told, is_live, demo_lens);
    let seen = *seen_ripples.peek();
    seen_ripples.set(demo_ripples);
    let has_new_ripple = demo_ripples > seen;
    if has_new_ripple {
        scene.tell(RIPPLE, "");
    }
    rsx! {
        canvas {
            aria_hidden: "true",
            class: "text-muted-foreground pointer-events-none absolute inset-0 size-full font-mono",
            "data-ndekoui-scene": scene.mark(),
            onmounted: move |event| scene.on_mounted(event),
        }
    }
}

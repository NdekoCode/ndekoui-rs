use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

const FRAME: &str =
    "bg-foreground/[0.02] relative isolate overflow-hidden rounded-2xl p-5 @md:p-10";

/// The zigzag tile: 16 by 10, drifting one whole tile to the side, so each
/// loop ends exactly where it began.
const TILE_WIDTH: &str = "16";

const TILE_HEIGHT: &str = "10";

const ZIGZAG: &str = "M0 7.5 4 2.5 8 7.5 12 2.5 16 7.5";

const HAIRLINE: &str = "stroke-width:var(--hairline, 1px)";

/// The layer reaches one tile past the left edge, so the drift never
/// uncovers a corner.
const LAYER_STYLE: &str = "top:0;left:-16px;right:0;bottom:0";

/// Where the script takes the mark of the frame.
const MARK_SLOT: &str = "__MARK__";

/// One Web Animation on the transform of the layer, made once and only
/// paused or played: it runs on the compositor while a fifth of the frame
/// is on screen in a shown tab, and stays where it stopped otherwise. A
/// message stops it for good. The drift takes 3200ms per tile, slow enough
/// to read as a texture.
const DRIFT: &str = r#"
await new Promise(requestAnimationFrame);
const frame = document.querySelector(`[data-ndekoui-pattern="__MARK__"]`);
const layer = frame?.firstElementChild?.firstElementChild;
if (!layer) {
  return;
}
const animation = layer.animate(
  [{ transform: "translate(0px, 0px)" }, { transform: "translate(16px, 0px)" }],
  { duration: 3200, iterations: Infinity, easing: "linear" },
);
animation.pause();
let isInView = false;
const follow = () => {
  const isShown = document.visibilityState === "visible";
  if (isInView && isShown) {
    animation.play();
    return;
  }
  animation.pause();
};
const observer = new IntersectionObserver((entries) => {
  for (const entry of entries) {
    isInView = entry.isIntersecting;
  }
  follow();
}, { threshold: 0.2 });
observer.observe(frame);
document.addEventListener("visibilitychange", follow);
await dioxus.recv();
observer.disconnect();
document.removeEventListener("visibilitychange", follow);
animation.cancel();
"#;

fn mark_once_mounted(mark: &str, is_mounted: bool) -> Option<String> {
    if !is_mounted {
        return None;
    }
    Some(mark.to_string())
}

/// Tells the drift that runs, if any, to stop.
fn stop_drift(mut drift: CopyValue<Option<Eval>>) {
    let taken = drift.try_write();
    let Ok(mut taken) = taken else {
        return;
    };
    let stopped = taken.take();
    drop(taken);
    let Some(stopped) = stopped else {
        return;
    };
    let _ = stopped.send(true);
}

/// A tray drawn with a pattern of hairlines around a solid panel. The
/// pattern drifts while the tray is on screen, stops off screen and in a
/// hidden tab, and stays still under reduced motion.
#[component]
pub fn PatternFrame(#[props(into)] class: Option<String>, children: Element) -> Element {
    let raw_id = use_id();
    let mark = use_id();
    let mut is_mounted = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut drift = use_hook(|| CopyValue::new(None::<Eval>));
    let drift_mark = mark.clone();
    // Effects run after mount, and never on the server.
    use_effect(move || {
        let reduces = should_reduce_motion();
        let has_mounted = is_mounted();
        stop_drift(drift);
        if !has_mounted {
            return;
        }
        if reduces {
            return;
        }
        let script = DRIFT.replace(MARK_SLOT, &drift_mark);
        let started = document::eval(&script);
        drift.set(Some(started));
    });
    use_drop(move || stop_drift(drift));
    let pattern_id = format!("pattern-{raw_id}");
    let fill = format!("url(#{pattern_id})");
    let frame_mark = mark_once_mounted(&mark, is_mounted());
    let caller = class.unwrap_or_default();
    let classes = cn(&[FRAME, &caller]);
    rsx! {
        div {
            class: classes,
            "data-ndekoui-pattern": frame_mark,
            onmounted: move |_| is_mounted.set(true),
            div {
                aria_hidden: "true",
                class: "pointer-events-none absolute inset-0 -z-10",
                div { style: LAYER_STYLE, class: "absolute",
                    svg { class: "text-border size-full",
                        defs {
                            pattern {
                                id: "{pattern_id}",
                                "width": TILE_WIDTH,
                                "height": TILE_HEIGHT,
                                "patternUnits": "userSpaceOnUse",
                                path {
                                    "d": ZIGZAG,
                                    "fill": "none",
                                    "stroke": "currentColor",
                                    "stroke-linejoin": "round",
                                    style: HAIRLINE,
                                }
                            }
                        }
                        rect { "width": "100%", "height": "100%", "fill": fill }
                    }
                }
            }
            {children}
        }
    }
}

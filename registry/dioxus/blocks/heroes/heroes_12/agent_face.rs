use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_agent_run::use_document_visible;

use super::data::HERO;
use super::use_gaze::use_gaze;

/// The stroke weight of the icon module, kept at the same width however
/// large the drawing is shown.
const STROKE_WIDTH: f64 = 1.75;

const OUTLINE: &str = "stroke-foreground/70";

const PLATE: &str = "fill-card stroke-foreground/70";

const VISOR: &str = "fill-muted stroke-foreground/70";

const EYE: &str = "fill-foreground origin-center [transform-box:fill-box]";

const EYES_FOLLOW_GAZE: &str = "transition-transform duration-150 ease-out [transform:translate(calc(var(--gaze-x,0)*1px),calc(var(--gaze-y,0)*1px))]";

/// Where the script takes the mark of the face.
const MARK_SLOT: &str = "__MARK__";

/// Sends whether three tenths of the face are on screen each time it
/// crosses that share, until it receives anything. It waits up to a
/// second of frames for the face, whose mark comes only once it has
/// mounted.
const WATCH_VIEW: &str = r#"
let element = null;
for (let frame = 0; frame < 60 && !element; frame += 1) {
  await new Promise(requestAnimationFrame);
  element = document.querySelector(`[data-ndekoui-face="__MARK__"]`);
}
if (!element) {
  return;
}
function follow(entries) {
  const latest = entries.at(-1);
  if (latest) {
    dioxus.send(latest.isIntersecting);
  }
}
const observer = new IntersectionObserver(follow, { threshold: 0.3 });
observer.observe(element);
await dioxus.recv();
observer.disconnect();
"#;

/// The face's mark, once it has mounted, so the server render has none.
fn face_mark_of(has_mounted: bool, mark: &str) -> Option<String> {
    if !has_mounted {
        return None;
    }
    Some(mark.to_string())
}

/// Stops watching when the face goes away.
struct ViewWatch {
    watch: Eval,
}

impl Drop for ViewWatch {
    fn drop(&mut self) {
        // Any message stops the script, and a page already gone has
        // nothing left to stop.
        let _ = self.watch.send(false);
    }
}

async fn follow_view(mark: String, mut is_in_view: Signal<bool>) {
    let script = WATCH_VIEW.replace(MARK_SLOT, &mark);
    let watch = document::eval(&script);
    let mut view = ViewWatch { watch };
    loop {
        let received = view.watch.recv::<bool>().await;
        let Ok(is_shown) = received else {
            break;
        };
        is_in_view.set(is_shown);
    }
}

/// The assistant's face: a small robot whose eyes follow the pointer,
/// glance about and blink while it is on screen in a shown tab, and rest
/// under reduced motion.
#[component]
pub fn AgentFace() -> Element {
    let mark = use_id();
    let mut is_mounted = use_signal(|| false);
    let is_in_view = use_signal(|| false);
    let is_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    let watched = mark.clone();
    // Effects run after mount, and never on the server.
    use_effect(move || {
        let has_mounted = is_mounted();
        if !has_mounted {
            return;
        }
        spawn(follow_view(watched.clone(), is_in_view));
    });
    let is_on_screen = is_in_view();
    let is_tab_shown = is_visible();
    let is_still = should_reduce_motion();
    let is_shown = is_on_screen && is_tab_shown;
    let is_active = is_shown && !is_still;
    use_gaze(&mark, is_active);
    let face_mark = face_mark_of(is_mounted(), &mark);
    rsx! {
        div { class: "flex flex-col items-start gap-3",
            div { class: "bg-foreground/[0.04] size-32 rounded-2xl p-4 @3xl:size-40",
                svg {
                    "data-ndekoui-face": face_mark,
                    onmounted: move |_| is_mounted.set(true),
                    "viewBox": "0 0 96 96",
                    "fill": "none",
                    "stroke-width": "{STROKE_WIDTH}",
                    "stroke-linecap": "round",
                    "stroke-linejoin": "round",
                    "aria-hidden": "true",
                    class: "size-full **:[vector-effect:non-scaling-stroke]",
                    path { "d": "M48 20V12", class: OUTLINE }
                    circle {
                        "cx": "48",
                        "cy": "9",
                        "r": "3.5",
                        class: "fill-primary stroke-primary",
                    }
                    rect {
                        "x": "7",
                        "y": "41",
                        "width": "7",
                        "height": "18",
                        "rx": "3.5",
                        class: PLATE,
                    }
                    rect {
                        "x": "82",
                        "y": "41",
                        "width": "7",
                        "height": "18",
                        "rx": "3.5",
                        class: PLATE,
                    }
                    rect {
                        "x": "14",
                        "y": "20",
                        "width": "68",
                        "height": "58",
                        "rx": "20",
                        class: PLATE,
                    }
                    rect {
                        "x": "24",
                        "y": "36",
                        "width": "48",
                        "height": "24",
                        "rx": "12",
                        class: VISOR,
                    }
                    g { class: EYES_FOLLOW_GAZE,
                        rect {
                            "data-eye": "",
                            "x": "38",
                            "y": "42",
                            "width": "6",
                            "height": "12",
                            "rx": "3",
                            class: EYE,
                        }
                        rect {
                            "data-eye": "",
                            "x": "52",
                            "y": "42",
                            "width": "6",
                            "height": "12",
                            "rx": "3",
                            class: EYE,
                        }
                    }
                    path { "d": "M41 68q7 4.5 14 0", class: OUTLINE }
                }
            }
            div { class: "flex flex-col",
                p { class: "text-[13px] font-medium", "{HERO.agent_name}" }
                p { class: "text-muted-foreground text-xs", "{HERO.agent_role}" }
            }
        }
    }
}

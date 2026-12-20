//! The living icons play their one-shot acts with a script in the page,
//! since Dioxus desktop and mobile run Rust outside the webview.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowRightIcon, BellIcon};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use super::use_pose::Pose;

/// The icons that answer the hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LivingIconName {
    Arrow,
    Download,
    Bin,
    Bell,
}

/// One-shot keyframes and their options, written as JSON.
struct Act {
    keyframes: String,
    options: &'static str,
}

/// What a glyph plays when it is reached and when it is pressed.
struct Acts {
    hover: Act,
    press: Act,
}

const SWING_OFFSETS: [f64; 6] = [0.0, 0.16, 0.42, 0.64, 0.82, 1.0];

const SWING_REACH: [f64; 6] = [0.0, 1.0, -0.75, 0.45, -0.2, 0.0];

/// The bell hangs from its top, a little below the top of its box.
const BELL_HINGE: &str = "transform-origin:50% 8%";

/// The lid turns about its left end, which is where the bin's hinge would
/// be.
const LID_HINGE: &str = "transform-origin:4px 7.5px";

const POSE_MOTION: &str = "transition-transform duration-200 ease-(--ease-out-strong)";

/// The arrow leaves through the right edge of its slot and comes back from
/// the left edge, with a short beat of an empty slot between.
const ARROW_ROLL: &str = r#"[{"offset":0,"transform":"translateX(0%)","opacity":1,"easing":"cubic-bezier(0.77, 0, 0.175, 1)"},{"offset":0.4,"transform":"translateX(130%)","opacity":0},{"offset":0.46,"transform":"translateX(-130%)","opacity":0,"easing":"cubic-bezier(0.23, 1, 0.32, 1)"},{"offset":1,"transform":"translateX(0%)","opacity":1}]"#;

const ARROW_POKE: &str = r#"[{"offset":0,"transform":"translateX(0px)"},{"offset":0.4,"transform":"translateX(2.5px)"},{"offset":1,"transform":"translateX(0px)"}]"#;

const ARROW_ROLL_OPTIONS: &str = r#"{"duration":560}"#;

const ARROW_POKE_OPTIONS: &str = r#"{"duration":280,"easing":"cubic-bezier(0.23, 1, 0.32, 1)"}"#;

const BELL_HOVER_OPTIONS: &str = r#"{"duration":800}"#;

const BELL_PRESS_OPTIONS: &str = r#"{"duration":520}"#;

/// Finds the glyph by its mark and plays the keyframes once.
const PLAY_ACT: &str = r#"
const element = document.querySelector(`[data-ndekoui-act="__MARK__"]`);
if (!element?.animate) {
  return;
}
element.animate(__KEYFRAMES__, __OPTIONS__);
"#;

fn swing_frame_of(offset: f64, reach: f64, amplitude: f64) -> String {
    let angle = amplitude * reach;
    format!(r#"{{"offset":{offset},"transform":"rotate({angle}deg)","easing":"ease-in-out"}}"#)
}

fn swing_keyframes_of(amplitude: f64) -> String {
    let frames: Vec<String> = SWING_OFFSETS
        .iter()
        .zip(SWING_REACH)
        .map(|(offset, reach)| swing_frame_of(*offset, reach, amplitude))
        .collect();
    let joined = frames.join(",");
    format!("[{joined}]")
}

fn arrow_acts() -> Acts {
    let hover = Act {
        keyframes: ARROW_ROLL.to_string(),
        options: ARROW_ROLL_OPTIONS,
    };
    let press = Act {
        keyframes: ARROW_POKE.to_string(),
        options: ARROW_POKE_OPTIONS,
    };
    Acts { hover, press }
}

fn bell_acts() -> Acts {
    let hover = Act {
        keyframes: swing_keyframes_of(14.0),
        options: BELL_HOVER_OPTIONS,
    };
    let press = Act {
        keyframes: swing_keyframes_of(20.0),
        options: BELL_PRESS_OPTIONS,
    };
    Acts { hover, press }
}

fn arrow_drop_of(pose: Pose) -> &'static str {
    match pose {
        Pose::Rest => "transform:translateY(0px)",
        Pose::Hover => "transform:translateY(2.4px)",
        Pose::Press => "transform:translateY(3.6px)",
    }
}

fn lid_turn_of(pose: Pose) -> &'static str {
    match pose {
        Pose::Rest => "transform:translateY(0px) rotate(0deg)",
        Pose::Hover => "transform:translateY(-1.5px) rotate(-12deg)",
        Pose::Press => "transform:translateY(0.9px) rotate(0deg)",
    }
}

/// The act a change of pose plays, if any: the press act on any press, the
/// hover act when the control is reached from rest.
fn act_of(previous: Pose, pose: Pose, acts: &Acts) -> Option<&Act> {
    if pose == Pose::Press {
        return Some(&acts.press);
    }
    let is_hover = pose == Pose::Hover;
    let was_rest = previous == Pose::Rest;
    let starts_hover = is_hover && was_rest;
    if starts_hover {
        return Some(&acts.hover);
    }
    None
}

/// The element that plays the acts: give it `mark()` as its
/// `data-ndekoui-act` attribute, and its `onmounted` event.
#[derive(Clone, Copy, PartialEq)]
struct ActTarget {
    mark: Signal<String>,
    is_mounted: Signal<bool>,
}

impl ActTarget {
    /// The element's `data-ndekoui-act` attribute, once it has mounted, so
    /// the server render matches React's.
    fn mark(&self) -> Option<String> {
        let has_mounted = (self.is_mounted)();
        if !has_mounted {
            return None;
        }
        let mark = (self.mark)();
        Some(mark)
    }

    fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }
}

/// Plays an act on the element when the pose changes. Nothing plays under
/// reduced motion.
fn use_acts(pose: Pose, acts_of: fn() -> Acts) -> ActTarget {
    let id = use_id();
    let mark = use_signal(|| id);
    let is_mounted = use_signal(|| false);
    let is_still = use_prefers_reduced_motion();
    let mut before = use_hook(|| CopyValue::new(Pose::Rest));
    // Effects run after mount, and never on the server.
    use_effect(use_reactive((&pose,), move |(pose,)| {
        let previous = *before.peek();
        before.set(pose);
        let has_mounted = *is_mounted.peek();
        if !has_mounted {
            return;
        }
        let has_changed = previous != pose;
        if !has_changed {
            return;
        }
        let reduces = *is_still.peek();
        if reduces {
            return;
        }
        let acts = acts_of();
        let Some(act) = act_of(previous, pose, &acts) else {
            return;
        };
        let current = mark.peek().clone();
        let script = PLAY_ACT.replace("__MARK__", &current);
        let script = script.replace("__KEYFRAMES__", &act.keyframes);
        let script = script.replace("__OPTIONS__", act.options);
        // The script needs no answer: it runs on its own.
        let _ = document::eval(&script);
    }));
    ActTarget { mark, is_mounted }
}

#[component]
fn ArrowGlyph(pose: Pose) -> Element {
    let target = use_acts(pose, arrow_acts);
    rsx! {
        span {
            "aria-hidden": "true",
            class: "flex size-4 shrink-0 items-center justify-center overflow-hidden",
            span {
                class: "flex",
                "data-ndekoui-act": target.mark(),
                onmounted: move |event| target.on_mounted(event),
                ArrowRightIcon {}
            }
        }
    }
}

#[component]
fn BellGlyph(pose: Pose) -> Element {
    let target = use_acts(pose, bell_acts);
    rsx! {
        span {
            "aria-hidden": "true",
            style: BELL_HINGE,
            class: "flex shrink-0",
            "data-ndekoui-act": target.mark(),
            onmounted: move |event| target.on_mounted(event),
            BellIcon {}
        }
    }
}

/// The module's tray and arrow cannot move apart, so this one draws them
/// as two parts on the same grid and stroke.
#[component]
fn DownloadGlyph(pose: Pose) -> Element {
    let drop = arrow_drop_of(pose);
    rsx! {
        svg {
            "viewBox": "0 0 24 24",
            "fill": "none",
            "stroke": "currentColor",
            "stroke-width": "1.75",
            "stroke-linecap": "round",
            "stroke-linejoin": "round",
            "aria-hidden": "true",
            class: "size-4",
            g { style: drop, class: POSE_MOTION,
                path { "d": "M12 3.5v11" }
                path { "d": "m7.5 10 4.5 4.5 4.5-4.5" }
            }
            path { "d": "M4.5 15.5v2.2a2.3 2.3 0 0 0 2.3 2.3h10.4a2.3 2.3 0 0 0 2.3-2.3v-2.2" }
        }
    }
}

/// The module's bin draws its lid and its body as one shape, so the lid
/// cannot lift; this one draws them apart.
#[component]
fn BinGlyph(pose: Pose) -> Element {
    let turn = lid_turn_of(pose);
    let lid = format!("{turn};{LID_HINGE}");
    rsx! {
        svg {
            "viewBox": "0 0 24 24",
            "fill": "none",
            "stroke": "currentColor",
            "stroke-width": "1.75",
            "stroke-linecap": "round",
            "stroke-linejoin": "round",
            "aria-hidden": "true",
            class: "size-4",
            g { style: lid, class: POSE_MOTION,
                path { "d": "M4 7.5h16" }
                path { "d": "M9.5 7.5V6.1A1.1 1.1 0 0 1 10.6 5h2.8a1.1 1.1 0 0 1 1.1 1.1v1.4" }
            }
            path { "d": "M6 7.5l.85 11.1a2 2 0 0 0 2 1.9h6.3a2 2 0 0 0 2-1.9L18 7.5" }
            path { "d": "M10.2 11.5v5M13.8 11.5v5" }
        }
    }
}

/// The icon of `icon` in `pose`: the arrow leaves and returns, the bin
/// lifts its lid, the bell swings once, the download drops.
#[component]
pub fn LivingGlyph(icon: LivingIconName, pose: Pose) -> Element {
    match icon {
        LivingIconName::Arrow => rsx! {
            ArrowGlyph { pose }
        },
        LivingIconName::Download => rsx! {
            DownloadGlyph { pose }
        },
        LivingIconName::Bin => rsx! {
            BinGlyph { pose }
        },
        LivingIconName::Bell => rsx! {
            BellGlyph { pose }
        },
    }
}

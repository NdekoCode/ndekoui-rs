//! The strokes a thinking mark lands on when the work is done.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// Where the script takes the mark of the stroke it draws.
const MARK_SLOT: &str = "__MARK__";

const DURATION_SLOT: &str = "__DURATION__";

const DELAY_SLOT: &str = "__DELAY__";

/// Draws the stroke from its start, on a path of length 1, and holds it
/// drawn.
const DRAW_STROKE: &str = r#"
requestAnimationFrame(() => {
  const stroke = document.querySelector('[data-ndekoui-stroke="__MARK__"]');
  if (!stroke) {
    return;
  }
  const keyframes = [{ strokeDasharray: "0 1" }, { strokeDasharray: "1 1" }];
  const options = {
    duration: __DURATION__,
    delay: __DELAY__,
    easing: "cubic-bezier(0.23, 1, 0.32, 1)",
    fill: "both",
  };
  try {
    stroke.animate(keyframes, options);
  } catch {
    stroke.setAttribute("stroke-dasharray", "1 1");
  }
});
"#;

const NOT_DRAWN: &str = "0 1";

const DRAWN: &str = "1 1";

/// The number of the next stroke that draws itself.
static NEXT_STROKE: AtomicU64 = AtomicU64::new(0);

const FADE_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const LEAVE: Transition = Transition::tween(0.1, CubicBezier::new(0.0, 0.0, 0.58, 1.0));

const SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

fn layer_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let initial = layer_start_of(should_reduce_motion);
    PresenceMotion {
        initial,
        animate: SHOWN,
        exit: HIDDEN,
        transition: FADE_IN,
        delay: 0.0,
        exit_transition: LEAVE,
        exit_delay: 0.0,
    }
}

fn layer_start_of(should_reduce_motion: bool) -> Target {
    if should_reduce_motion {
        return HIDDEN;
    }
    SHOWN
}

/// The strokes a mark lands on when the work is done, over the whole mark,
/// in the text colour of success. It leaves faster than it came, and under
/// reduced motion it fades in already drawn.
#[component]
pub fn DoneLayer(
    /// The work is done: the layer comes in, and leaves when it starts again.
    is_shown: bool,
    /// Inside a 24 by 24 box.
    children: Element,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = layer_motion_of(should_reduce_motion());
    let presence = use_presence(is_shown, motion);
    rsx! {
        if presence.is_mounted() {
            svg {
                "viewBox": "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                "stroke-linecap": "round",
                "stroke-linejoin": "round",
                class: "text-success-foreground absolute inset-0 size-full",
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                {children}
            }
        }
    }
}

/// A stroke that draws itself from its start: give it `pathLength="1"`,
/// `stroke-dashoffset="0"`, `dash_array()` as its `stroke-dasharray`,
/// `mark()` as its `data-ndekoui-stroke` and its `onmounted` event.
#[derive(Clone, Copy, PartialEq)]
pub struct DrawnStroke {
    number: u64,
    is_mounted: Signal<bool>,
    is_still: bool,
}

impl DrawnStroke {
    /// Nothing drawn until the script draws it; already drawn under reduced
    /// motion.
    pub fn dash_array(&self) -> &'static str {
        if self.is_still {
            return DRAWN;
        }
        NOT_DRAWN
    }

    /// The value of the stroke's `data-ndekoui-stroke` attribute, once it
    /// has mounted.
    pub fn mark(&self) -> Option<String> {
        let has_mounted = (self.is_mounted)();
        if !has_mounted {
            return None;
        }
        let value = self.number.to_string();
        Some(value)
    }

    /// Give it the stroke's `onmounted` event.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }
}

/// A stroke that draws itself from its start over `duration_s` seconds,
/// after `delay_s`; already drawn under reduced motion.
pub fn use_drawn_stroke(duration_s: f64, delay_s: f64) -> DrawnStroke {
    let number = use_hook(next_stroke_number);
    let is_mounted = use_signal(|| false);
    // The preference the page knows as the stroke mounts.
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_still = use_hook(|| should_reduce_motion.cloned());
    let stroke = DrawnStroke {
        number,
        is_mounted,
        is_still,
    };
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let has_mounted = is_mounted();
        if !has_mounted {
            return;
        }
        if is_still {
            return;
        }
        let mark = number.to_string();
        let duration_ms = duration_s * MILLISECONDS_PER_SECOND;
        let delay_ms = delay_s * MILLISECONDS_PER_SECOND;
        let duration = duration_ms.to_string();
        let delay = delay_ms.to_string();
        let source = DRAW_STROKE.replace(MARK_SLOT, &mark);
        let source = source.replace(DURATION_SLOT, &duration);
        let source = source.replace(DELAY_SLOT, &delay);
        let _ = document::eval(&source);
    });
    stroke
}

fn next_stroke_number() -> u64 {
    NEXT_STROKE.fetch_add(1, Ordering::Relaxed)
}

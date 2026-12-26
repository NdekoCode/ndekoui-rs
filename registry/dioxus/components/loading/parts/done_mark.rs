use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

const MARK_SLOT: &str = "__MARK__";

const DURATION_SLOT: &str = "__DURATION__";

const DELAY_SLOT: &str = "__DELAY__";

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

#[component]
pub fn DoneLayer(is_shown: bool, children: Element) -> Element {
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

#[derive(Clone, Copy, PartialEq)]
pub struct DrawnStroke {
    number: u64,
    is_mounted: Signal<bool>,
    is_still: bool,
}

impl DrawnStroke {
    pub fn dash_array(&self) -> &'static str {
        if self.is_still {
            return DRAWN;
        }
        NOT_DRAWN
    }

    pub fn mark(&self) -> Option<String> {
        let has_mounted = (self.is_mounted)();
        if !has_mounted {
            return None;
        }
        let value = self.number.to_string();
        Some(value)
    }

    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }
}

pub fn use_drawn_stroke(duration_s: f64, delay_s: f64) -> DrawnStroke {
    let number = use_hook(next_stroke_number);
    let is_mounted = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_still = use_hook(|| should_reduce_motion.cloned());
    let stroke = DrawnStroke {
        number,
        is_mounted,
        is_still,
    };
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

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, SpringOptions, Target, Transition, use_page_script, use_presence,
    use_spring_follow,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

const FOLLOW: &str = r#"
const isAttached = __ATTACHED__;
const parent = element.parentElement;
dioxus.send(['place', window.innerWidth / 2, window.innerHeight / 2]);
listen(document, 'mousemove', (event) => {
  dioxus.send(['move', event.clientX, event.clientY]);
});
if (isAttached) {
  document.body.style.cursor = 'auto';
} else {
  document.body.style.cursor = 'none';
  onClose(() => {
    document.body.style.cursor = 'auto';
  });
}
if (isAttached && parent) {
  listen(parent, 'mouseenter', () => {
    parent.style.cursor = 'none';
    dioxus.send(['enter', 0, 0]);
  });
  listen(parent, 'mouseleave', () => {
    parent.style.cursor = 'auto';
    dioxus.send(['leave', 0, 0]);
  });
}
"#;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CursorVariants {
    pub initial: Target,
    pub animate: Target,
    pub exit: Target,
}

const NO_VARIANTS: CursorVariants = CursorVariants {
    initial: Target::NONE,
    animate: Target::NONE,
    exit: Target::NONE,
};

const TIGHT_SPRING: SpringOptions = SpringOptions {
    duration: Some(0.0),
    ..SpringOptions::NONE
};

const DEFAULT_TRANSITION: Transition =
    Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const CURSOR_CLASS: &str = "pointer-events-none fixed top-0 left-0 z-50";

fn faded(look: Target) -> Target {
    Target {
        scale: None,
        height: None,
        ..look
    }
}

fn variants_of(variants: Option<CursorVariants>, reduces_motion: bool) -> CursorVariants {
    let variants = variants.unwrap_or(NO_VARIANTS);
    if !reduces_motion {
        return variants;
    }
    CursorVariants {
        initial: faded(variants.initial),
        animate: faded(variants.animate),
        exit: faded(variants.exit),
    }
}

fn motion_of(variants: CursorVariants, transition: Transition) -> PresenceMotion {
    PresenceMotion {
        initial: variants.initial,
        animate: variants.animate,
        exit: variants.exit,
        transition,
        delay: 0.0,
        exit_transition: transition,
        exit_delay: 0.0,
    }
}

fn transform_of(x: f64, y: f64) -> String {
    let mut parts = Vec::new();
    if x != 0.0 {
        parts.push(format!("translateX({x}px)"));
    }
    if y != 0.0 {
        parts.push(format!("translateY({y}px)"));
    }
    parts.push("translateX(-50%)".to_string());
    parts.push("translateY(-50%)".to_string());
    parts.join(" ")
}

#[component]
pub fn Cursor(
    children: Element,
    #[props(into)] class: Option<String>,
    #[props(default = TIGHT_SPRING)] spring_config: SpringOptions,
    #[props(default)] attach_to_parent: bool,
    transition: Option<Transition>,
    variants: Option<CursorVariants>,
    on_position_change: Option<EventHandler<(f64, f64)>>,
) -> Element {
    let mut is_visible = use_signal(|| !attach_to_parent);
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let x = use_spring_follow(0.0, spring_config);
    let y = use_spring_follow(0.0, spring_config);
    let transition = transition.unwrap_or(DEFAULT_TRANSITION);
    let variants = variants_of(variants, prefers_reduced_motion());
    let motion = motion_of(variants, transition);
    let presence = use_presence(is_visible(), motion);
    let source = FOLLOW.replace("__ATTACHED__", &attach_to_parent.to_string());
    let page = use_page_script(
        &source,
        move |(kind, pointer_x, pointer_y): (String, f64, f64)| {
            if kind == "enter" {
                is_visible.set(true);
                return;
            }
            if kind == "leave" {
                is_visible.set(false);
                return;
            }
            if *prefers_reduced_motion.peek() {
                x.jump(pointer_x);
                y.jump(pointer_y);
            } else {
                x.aim(pointer_x);
                y.aim(pointer_y);
            }
            if kind != "move" {
                return;
            }
            if let Some(on_position_change) = on_position_change {
                on_position_change.call((pointer_x, pointer_y));
            }
        },
    );
    let caller_class = class.unwrap_or_default();
    let cursor_class = cn(&[CURSOR_CLASS, &caller_class]);
    let transform = transform_of(x.get(), y.get());

    rsx! {
        div {
            class: cursor_class,
            style: "transform:{transform}",
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
            if presence.is_mounted() {
                div {
                    style: presence.style(),
                    "data-ndekoui-presence": presence.mark(),
                    onmounted: move |event| presence.on_mounted(event),
                    {children}
                }
            }
        }
    }
}

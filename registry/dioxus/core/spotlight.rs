use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{SpringOptions, use_page_script, use_spring_follow};
use ndekoui_dioxus::use_prefers_reduced_motion;

const FOLLOW_SPRING: SpringOptions = SpringOptions {
    bounce: Some(0.0),
    ..SpringOptions::NONE
};

const LIGHT_CLASS: &str = "pointer-events-none absolute rounded-full bg-[radial-gradient(circle_at_center,var(--tw-gradient-stops),transparent_80%)] blur-xl transition-opacity duration-200";

const LIGHT_COLORS: &str = "from-foreground/20 via-foreground/10 to-foreground/5";

const FOLLOW: &str = r#"
const parent = element.parentElement;
if (!parent) {
  return;
}
parent.style.position = 'relative';
parent.style.overflow = 'hidden';
function follow(event) {
  const rect = parent.getBoundingClientRect();
  const x = event.clientX - rect.left;
  const y = event.clientY - rect.top;
  dioxus.send([null, [x, y]]);
}
listen(parent, 'mousemove', follow);
listen(parent, 'mouseenter', () => dioxus.send([true, null]));
listen(parent, 'mouseleave', () => dioxus.send([false, null]));
"#;

type Report = (Option<bool>, Option<(f64, f64)>);

fn visibility_of(is_hovered: bool) -> &'static str {
    if is_hovered {
        return "opacity-100";
    }
    "opacity-0"
}

#[component]
pub fn Spotlight(
    #[props(into)] class: Option<String>,
    #[props(default = 200.0)] size: f64,
    #[props(default = FOLLOW_SPRING)] spring_options: SpringOptions,
) -> Element {
    let mut is_hovered = use_signal(|| false);
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let x = use_spring_follow(0.0, spring_options);
    let y = use_spring_follow(0.0, spring_options);
    let page = use_page_script(FOLLOW, move |(hover, place): Report| {
        if let Some(hover) = hover {
            is_hovered.set(hover);
        }
        let Some((pointer_x, pointer_y)) = place else {
            return;
        };
        if *prefers_reduced_motion.peek() {
            x.jump(pointer_x);
            y.jump(pointer_y);
            return;
        }
        x.aim(pointer_x);
        y.aim(pointer_y);
    });
    let half = size / 2.0;
    let left = x.get() - half;
    let top = y.get() - half;
    let visibility = visibility_of(is_hovered());
    let caller_class = class.unwrap_or_default();
    let light_class = cn(&[LIGHT_CLASS, LIGHT_COLORS, visibility, &caller_class]);

    rsx! {
        div {
            class: light_class,
            style: "width:{size}px;height:{size}px;left:{left}px;top:{top}px",
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
        }
    }
}

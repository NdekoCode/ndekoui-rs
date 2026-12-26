use dioxus::prelude::*;
use ndekoui_dioxus::motion::{SpringOptions, use_page_script, use_spring_follow};
use ndekoui_dioxus::use_prefers_reduced_motion;

const HALF: f64 = 0.5;

const FOLLOW: &str = r#"
function follow(event) {
  const rect = element.getBoundingClientRect();
  const x = (event.clientX - rect.left) / rect.width - 0.5;
  const y = (event.clientY - rect.top) / rect.height - 0.5;
  dioxus.send([x, y]);
}
listen(element, 'mousemove', follow);
listen(element, 'mouseleave', () => dioxus.send(null));
"#;

fn along(position: f64, from: f64, to: f64) -> f64 {
    let clamped = position.clamp(-HALF, HALF);
    let progress = clamped + HALF;
    let span = to - from;
    from + span * progress
}

fn transform_of(x: f64, y: f64, factor: f64) -> String {
    let rotate_x = along(y, -factor, factor);
    let rotate_y = along(x, factor, -factor);
    format!("perspective(1000px) rotateX({rotate_x}deg) rotateY({rotate_y}deg)")
}

fn signed_factor_of(rotation_factor: f64, is_revese: bool) -> f64 {
    if is_revese {
        return -rotation_factor;
    }
    rotation_factor
}

fn lead_style_of(style: Option<String>) -> String {
    let Some(style) = style else {
        return "transform-style:preserve-3d".to_string();
    };
    format!("transform-style:preserve-3d;{style}")
}

#[component]
pub fn Tilt(
    children: Element,
    #[props(into)] class: Option<String>,
    #[props(into)] style: Option<String>,
    #[props(default = 15.0)] rotation_factor: f64,
    #[props(default)] is_revese: bool,
    #[props(default = SpringOptions::NONE)] spring_options: SpringOptions,
) -> Element {
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let x = use_spring_follow(0.0, spring_options);
    let y = use_spring_follow(0.0, spring_options);
    let page = use_page_script(FOLLOW, move |pointer: Option<(f64, f64)>| {
        let Some((pointer_x, pointer_y)) = pointer else {
            x.aim(0.0);
            y.aim(0.0);
            return;
        };
        if *prefers_reduced_motion.peek() {
            return;
        }
        x.aim(pointer_x);
        y.aim(pointer_y);
    });
    let factor = signed_factor_of(rotation_factor, is_revese);
    let lead = lead_style_of(style);
    let transform = transform_of(x.get(), y.get(), factor);

    rsx! {
        div {
            class,
            style: "{lead};transform:{transform}",
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
            {children}
        }
    }
}

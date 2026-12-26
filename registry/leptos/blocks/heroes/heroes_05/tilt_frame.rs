use leptos::prelude::*;
use ndekoui_leptos::use_prefers_reduced_motion;

const TILT_DEGREES: f64 = 16.0;

const TILT_SCALE: f64 = 0.9;

const FLAT: &str = "transform:none";

fn mix(from: f64, to: f64, progress: f64) -> f64 {
    let span = to - from;
    from + span * progress
}

fn tilt_style_of(should_reduce_motion: bool, progress: f64) -> String {
    if should_reduce_motion {
        return FLAT.to_string();
    }
    let is_flat = progress >= 1.0;
    if is_flat {
        return FLAT.to_string();
    }
    let rotate_x = mix(TILT_DEGREES, 0.0, progress);
    let scale = mix(TILT_SCALE, 1.0, progress);
    format!("transform:scale({scale}) rotateX({rotate_x}deg)")
}

#[component]
pub fn TiltFrame(progress: Signal<f64>, children: Children) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let style = move || tilt_style_of(should_reduce_motion.get(), progress.get());
    view! {
        <div class="[perspective:1600px]">
            <div style=style class="origin-top">
                {children()}
            </div>
        </div>
    }
}

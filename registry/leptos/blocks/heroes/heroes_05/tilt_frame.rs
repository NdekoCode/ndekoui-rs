use leptos::prelude::*;
use ndekoui_leptos::use_prefers_reduced_motion;

/// Enough to read as a screen leaning back; with the scale, its near edge
/// never gets wider than the page.
const TILT_DEGREES: f64 = 16.0;

const TILT_SCALE: f64 = 0.9;

/// The flat look: motion writes `none` once every transform is at rest.
const FLAT: &str = "transform:none";

/// The value between `from` and `to` that `progress` reaches.
fn mix(from: f64, to: f64, progress: f64) -> f64 {
    let span = to - from;
    from + span * progress
}

/// The transform of the frame, written as motion writes it: the scale
/// first, then the tilt, and `none` once both are at rest.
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

/// Holds the product view tilted back in 3D and lays it flat as the
/// progress runs, from 0 at the top of the hero to 1 once the page scrolled
/// past the stretch that flattens it. Only the style follows the scroll.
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

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{KeyframeLoop, LoopTrack, use_keyframe_loop};
use ndekoui_leptos::use_prefers_reduced_motion;

const TEXT_CLASS: &str = "relative inline-block bg-[length:250%_100%,auto] bg-clip-text";

const COLOR_CLASS: &str = "text-transparent [--base-color:var(--muted-foreground)] [--base-gradient-color:var(--foreground)]";

const LIGHT_CLASS: &str = "[background-repeat:no-repeat,padding-box] [--bg:linear-gradient(90deg,transparent_calc(50%-var(--spread)),var(--base-gradient-color),transparent_calc(50%+var(--spread)))]";

const BACKGROUND: &str = "var(--bg), linear-gradient(var(--base-color), var(--base-color))";

const SWEEP_START: &str = "100% center";

const SWEEP_END: &str = "0% center";

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// The light crosses the text once per `duration`, without end, and stays
/// out of it under reduced motion.
fn sweep_of(duration: f64, should_reduce_motion: bool) -> KeyframeLoop {
    if should_reduce_motion {
        return KeyframeLoop::still();
    }
    let track = LoopTrack {
        property: "backgroundPosition",
        values: vec![SWEEP_START.to_string(), SWEEP_END.to_string()],
        keyframe_easing: None,
        easing: "linear".to_string(),
        duration_ms: duration * MILLISECONDS_PER_SECOND,
        delay_ms: 0.0,
    };
    KeyframeLoop {
        tracks: vec![track],
    }
}

/// The inline style: the light spreads further in a longer text.
fn style_of(text: &str, spread: f64) -> String {
    let length = text.encode_utf16().count();
    let dynamic_spread = length as f64 * spread;
    format!(
        "--spread:{dynamic_spread}px;background-image:{BACKGROUND};background-position:{SWEEP_START}"
    )
}

/// A text a light sweeps across, for a label that says something is under
/// way. Set `--base-color` and `--base-gradient-color` in `class` to change
/// its colors. Under reduced motion the text stays still.
#[component]
pub fn TextShimmer(
    /// The text the light crosses.
    #[prop(into)]
    text: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// How long one sweep takes, in seconds.
    #[prop(default = 2.0)]
    duration: f64,
    /// How wide the light is, in pixels for each character of the text.
    #[prop(default = 2.0)]
    spread: f64,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let sweep = Signal::derive(move || sweep_of(duration, should_reduce_motion.get()));
    let looped = use_keyframe_loop(sweep);
    let style = move || text.with(|text| style_of(text, spread));
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[TEXT_CLASS, COLOR_CLASS, LIGHT_CLASS, &caller_class])
    };

    view! {
        <p node_ref=looped class=root_class style=style>
            {move || text.get()}
        </p>
    }
}

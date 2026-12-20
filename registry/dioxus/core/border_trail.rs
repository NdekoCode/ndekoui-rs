use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{CubicBezier, use_page_script};
use ndekoui_dioxus::use_prefers_reduced_motion;

const MS_PER_SECOND: f64 = 1000.0;

const FRAME_CLASS: &str = "pointer-events-none absolute inset-0 rounded-[inherit] border border-transparent [mask-image:linear-gradient(transparent,transparent),linear-gradient(black,black)] [mask-composite:intersect] [mask-clip:padding-box,border-box]";

const TRAIL_CLASS: &str = "bg-muted-foreground absolute aspect-square";

/// Plays the laps from the top left corner, and says when the last one is
/// over: at once under reduced motion, where the trail stays at its start.
const TRAVEL: &str = r#"
const reducesMotion = __REDUCED__;
if (reducesMotion) {
  dioxus.send(true);
} else {
  const lap = [{ offsetDistance: '0%' }, { offsetDistance: '100%' }];
  const animation = element.animate(lap, {
    duration: __DURATION__,
    easing: '__EASE__',
    iterations: __LAPS__,
    fill: 'both',
  });
  animation.onfinish = () => dioxus.send(true);
  onClose(() => {
    animation.onfinish = null;
    animation.cancel();
  });
}
"#;

/// How the trail goes round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BorderTrailTransition {
    /// One lap, in seconds.
    pub duration: f64,
    /// The easing of each lap.
    pub ease: CubicBezier,
    /// How many laps follow the first one: `None` never stops.
    pub repeat: Option<u32>,
}

/// Five seconds a lap at an even pace, without end.
const DEFAULT_TRANSITION: BorderTrailTransition = BorderTrailTransition {
    duration: 5.0,
    ease: CubicBezier::new(0.0, 0.0, 1.0, 1.0),
    repeat: None,
};

/// The number of laps, as the script reads it.
fn laps_of(repeat: Option<u32>) -> String {
    let Some(repeat) = repeat else {
        return "Infinity".to_string();
    };
    let laps = f64::from(repeat) + 1.0;
    laps.to_string()
}

fn script_of(transition: &BorderTrailTransition, reduces_motion: bool) -> String {
    let duration = transition.duration * MS_PER_SECOND;
    let source = TRAVEL.replace("__REDUCED__", &reduces_motion.to_string());
    let source = source.replace("__DURATION__", &duration.to_string());
    let source = source.replace("__EASE__", &transition.ease.css());
    source.replace("__LAPS__", &laps_of(transition.repeat))
}

fn trail_style_of(size: f64, style: Option<String>) -> String {
    let path = format!("width:{size}px;offset-path:rect(0 auto auto 0 round {size}px)");
    let Some(style) = style else {
        return path;
    };
    format!("{path};{style}")
}

/// A light that travels along the border of the box around it, which must
/// be positioned. Under reduced motion it stays at its start.
#[component]
pub fn BorderTrail(
    /// Classes for the light, such as its colour.
    #[props(into)]
    class: Option<String>,
    /// The side of the light, in pixels.
    #[props(default = 60.0)]
    size: f64,
    /// How the light goes round: its lap, easing and number of laps.
    #[props(default = DEFAULT_TRANSITION)]
    transition: BorderTrailTransition,
    /// Called once the last lap is over.
    on_animation_complete: Option<EventHandler<()>>,
    /// More inline styles for the light.
    #[props(into)]
    style: Option<String>,
) -> Element {
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let source = script_of(&transition, prefers_reduced_motion());
    let page = use_page_script(&source, move |_: bool| {
        if let Some(on_animation_complete) = on_animation_complete {
            on_animation_complete.call(());
        }
    });
    let caller_class = class.unwrap_or_default();
    let trail_class = cn(&[TRAIL_CLASS, &caller_class]);
    let trail_style = trail_style_of(size, style);

    rsx! {
        div { class: FRAME_CLASS,
            div {
                class: trail_class,
                style: trail_style,
                "data-ndekoui-script": page.mark(),
                onmounted: move |event| page.on_mounted(event),
            }
        }
    }
}

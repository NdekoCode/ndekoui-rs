use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{CubicBezier, use_page_script};
use ndekoui_dioxus::use_prefers_reduced_motion;

const MS_PER_SECOND: f64 = 1000.0;

const FRAME_CLASS: &str = "pointer-events-none absolute inset-0 rounded-[inherit] border border-transparent [mask-image:linear-gradient(transparent,transparent),linear-gradient(black,black)] [mask-composite:intersect] [mask-clip:padding-box,border-box]";

const TRAIL_CLASS: &str = "bg-muted-foreground absolute aspect-square";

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BorderTrailTransition {
    pub duration: f64,
    pub ease: CubicBezier,
    pub repeat: Option<u32>,
}

const DEFAULT_TRANSITION: BorderTrailTransition = BorderTrailTransition {
    duration: 5.0,
    ease: CubicBezier::new(0.0, 0.0, 1.0, 1.0),
    repeat: None,
};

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

#[component]
pub fn BorderTrail(
    #[props(into)] class: Option<String>,
    #[props(default = 60.0)] size: f64,
    #[props(default = DEFAULT_TRANSITION)] transition: BorderTrailTransition,
    on_animation_complete: Option<EventHandler<()>>,
    #[props(into)] style: Option<String>,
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

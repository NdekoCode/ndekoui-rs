use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{CubicBezier, PlayTiming, PlayedKeyframes};
use ndekoui_leptos::use_prefers_reduced_motion;

const MS_PER_SECOND: f64 = 1000.0;

const FRAME_CLASS: &str = "pointer-events-none absolute inset-0 rounded-[inherit] border border-transparent [mask-image:linear-gradient(transparent,transparent),linear-gradient(black,black)] [mask-composite:intersect] [mask-clip:padding-box,border-box]";

const TRAIL_CLASS: &str = "bg-muted-foreground absolute aspect-square";

const LAP: &str = r#"[{"offsetDistance":"0%"},{"offsetDistance":"100%"}]"#;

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

fn laps_of(repeat: Option<u32>) -> f64 {
    let Some(repeat) = repeat else {
        return f64::INFINITY;
    };
    f64::from(repeat) + 1.0
}

fn timing_of(transition: &BorderTrailTransition) -> PlayTiming {
    PlayTiming {
        duration_ms: transition.duration * MS_PER_SECOND,
        rounds: laps_of(transition.repeat),
        easing: transition.ease.css(),
        alternates: false,
        holds: true,
    }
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
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = 60.0)] size: f64,
    #[prop(default = DEFAULT_TRANSITION)] transition: BorderTrailTransition,
    #[prop(into, optional)] on_animation_complete: Option<Callback<()>>,
    #[prop(into, optional)] style: MaybeProp<String>,
) -> impl IntoView {
    let trail = NodeRef::<Div>::new();
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let complete = move || {
        if let Some(on_animation_complete) = on_animation_complete {
            on_animation_complete.run(());
        }
    };
    Effect::new(move |_| {
        let Some(element) = trail.get() else {
            return;
        };
        if prefers_reduced_motion.get() {
            complete();
            return;
        }
        let timing = timing_of(&transition);
        let Some(mut played) = PlayedKeyframes::start(&element, LAP, &timing) else {
            return;
        };
        played.on_finish(complete);
        StoredValue::new_local(played);
    });
    let trail_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[TRAIL_CLASS, &caller_class])
    };
    let trail_style = move || trail_style_of(size, style.get());

    view! {
        <div class=FRAME_CLASS>
            <div node_ref=trail class=trail_class style=trail_style></div>
        </div>
    }
}

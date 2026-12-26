use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{PlayTiming, PlayedKeyframes, Transition, register_property};
use ndekoui_leptos::use_prefers_reduced_motion;

#[allow(dead_code, reason = "an app uses only some of the modes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GlowEffectMode {
    #[default]
    Rotate,
    Pulse,
    Breathe,
    ColorShift,
    FlowHorizontal,
    Static,
}

#[allow(dead_code, reason = "an app uses only some of the blurs")]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum GlowEffectBlur {
    Softest,
    Soft,
    #[default]
    Medium,
    Strong,
    Stronger,
    Strongest,
    None,
    Pixels(f64),
}

const DEFAULT_COLORS: [&str; 4] = [
    "var(--primary)",
    "var(--info)",
    "var(--success)",
    "var(--warning)",
];

const MS_PER_SECOND: f64 = 1000.0;

const GLOW_CLASS: &str = "pointer-events-none absolute inset-0 h-full w-full";

const SCALE_CLASS: &str = "scale-[var(--scale)] transform-gpu";

const ANGLE: &str = "--ndekoui-glow-angle";
const COLOR: &str = "--ndekoui-glow-color";
const NEXT_COLOR: &str = "--ndekoui-glow-next";

const TURN: &str = r#"[{"--ndekoui-glow-angle":"0deg"},{"--ndekoui-glow-angle":"360deg"}]"#;

fn blur_class_of(blur: GlowEffectBlur) -> String {
    let class = match blur {
        GlowEffectBlur::Softest => "blur-xs",
        GlowEffectBlur::Soft => "blur-sm",
        GlowEffectBlur::Medium => "blur-md",
        GlowEffectBlur::Strong => "blur-lg",
        GlowEffectBlur::Stronger | GlowEffectBlur::Strongest => "blur-xl",
        GlowEffectBlur::None => "blur-none",
        GlowEffectBlur::Pixels(radius) => return format!("blur-[{radius}px]"),
    };
    class.to_string()
}

fn background_of(mode: GlowEffectMode, colors: &[String]) -> String {
    let all = colors.join(", ");
    match mode {
        GlowEffectMode::Rotate => {
            format!("conic-gradient(from var({ANGLE}) at 50% 50%, {all})")
        }
        GlowEffectMode::Pulse | GlowEffectMode::Breathe => {
            format!("radial-gradient(circle at 50% 50%, var({COLOR}) 0%, transparent 100%)")
        }
        GlowEffectMode::ColorShift => {
            format!(
                "conic-gradient(from 0deg at 50% 50%, var({COLOR}) 0%, var({NEXT_COLOR}) 50%, var({COLOR}) 100%)"
            )
        }
        GlowEffectMode::FlowHorizontal => {
            format!("linear-gradient(to right, var({COLOR}), var({NEXT_COLOR}))")
        }
        GlowEffectMode::Static => format!("linear-gradient(to right, {all})"),
    }
}

fn color_keyframes_of(colors: &[String]) -> String {
    let mut keyframes = Vec::with_capacity(colors.len());
    for (index, color) in colors.iter().enumerate() {
        let next_index = (index + 1) % colors.len();
        let next = &colors[next_index];
        keyframes.push(format!(
            r#"{{"{COLOR}":{color:?},"{NEXT_COLOR}":{next:?}}}"#
        ));
    }
    let joined = keyframes.join(",");
    format!("[{joined}]")
}

fn scale_keyframes_of(scale: f64, peak: f64) -> String {
    let high = peak * scale;
    format!(
        r#"[{{"transform":"scale({scale})"}},{{"transform":"scale({high})"}},{{"transform":"scale({scale})"}}]"#
    )
}

const BRIGHTENING: &str = r#"[{"opacity":0.5},{"opacity":0.8},{"opacity":0.5}]"#;

fn keyframes_of(mode: GlowEffectMode, colors: &[String], scale: f64) -> Vec<String> {
    match mode {
        GlowEffectMode::Rotate => vec![TURN.to_string()],
        GlowEffectMode::Pulse => vec![
            color_keyframes_of(colors),
            scale_keyframes_of(scale, 1.1),
            BRIGHTENING.to_string(),
        ],
        GlowEffectMode::Breathe => {
            vec![color_keyframes_of(colors), scale_keyframes_of(scale, 1.05)]
        }
        GlowEffectMode::ColorShift | GlowEffectMode::FlowHorizontal => {
            vec![color_keyframes_of(colors)]
        }
        GlowEffectMode::Static => Vec::new(),
    }
}

fn timing_of(mode: GlowEffectMode, duration: f64, transition: Option<Transition>) -> PlayTiming {
    let Some(transition) = transition else {
        return PlayTiming {
            duration_ms: duration * MS_PER_SECOND,
            rounds: f64::INFINITY,
            easing: "linear".to_string(),
            alternates: mode != GlowEffectMode::Rotate,
            holds: true,
        };
    };
    PlayTiming {
        duration_ms: transition.milliseconds(),
        rounds: 1.0,
        easing: transition.css_timing().easing,
        alternates: false,
        holds: true,
    }
}

fn still_style_of(mode: GlowEffectMode, colors: &[String], scale: f64) -> String {
    let first = colors.first().cloned().unwrap_or_default();
    let next_index = 1 % colors.len().max(1);
    let next = colors.get(next_index).cloned().unwrap_or_default();
    let colors = format!("{ANGLE}:0deg;{COLOR}:{first};{NEXT_COLOR}:{next}");
    match mode {
        GlowEffectMode::Pulse => format!("{colors};transform:scale({scale});opacity:0.5"),
        GlowEffectMode::Breathe => format!("{colors};transform:scale({scale})"),
        _ => colors,
    }
}

fn frame_style_of(style: Option<String>, scale: f64) -> String {
    let own = format!("--scale:{scale};will-change:transform;backface-visibility:hidden");
    let Some(style) = style else {
        return own;
    };
    format!("{style};{own}")
}

#[component]
pub fn GlowEffect(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] style: MaybeProp<String>,
    #[prop(into, optional)] colors: Option<Vec<String>>,
    #[prop(optional)] mode: GlowEffectMode,
    #[prop(optional)] blur: GlowEffectBlur,
    #[prop(optional)] transition: Option<Transition>,
    #[prop(default = 1.0)] scale: f64,
    #[prop(default = 5.0)] duration: f64,
) -> impl IntoView {
    let glow = NodeRef::<Div>::new();
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let is_mounted = RwSignal::new(false);
    let colors = colors.unwrap_or_else(|| DEFAULT_COLORS.map(str::to_string).to_vec());
    let colors = StoredValue::new(colors);
    Effect::new(move |_| {
        register_property(ANGLE, "<angle>", false, "0deg");
        register_property(COLOR, "<color>", false, "transparent");
        register_property(NEXT_COLOR, "<color>", false, "transparent");
        is_mounted.set(true);
    });
    Effect::new(move |_| {
        let is_still = prefers_reduced_motion.get();
        let Some(glow) = glow.get() else {
            return;
        };
        if is_still {
            return;
        }
        let timing = timing_of(mode, duration, transition);
        let plan = colors.with_value(|colors| keyframes_of(mode, colors, scale));
        let mut playing = Vec::with_capacity(plan.len());
        for keyframes in &plan {
            let started = PlayedKeyframes::start(&glow, keyframes, &timing);
            playing.push(started);
        }
        StoredValue::new_local(playing);
    });
    let glow_style = move || {
        let frame = frame_style_of(style.get(), scale);
        if !is_mounted.get() {
            return frame;
        }
        let background = colors.with_value(|colors| background_of(mode, colors));
        let lit = format!("{frame};background:{background}");
        if !prefers_reduced_motion.get() {
            return lit;
        }
        let still = colors.with_value(|colors| still_style_of(mode, colors, scale));
        format!("{lit};{still}")
    };
    let glow_class = move || {
        let blur_class = blur_class_of(blur);
        let caller_class = class.get().unwrap_or_default();
        cn(&[GLOW_CLASS, SCALE_CLASS, &blur_class, &caller_class])
    };

    view! { <div node_ref=glow style=glow_style class=glow_class></div> }
}

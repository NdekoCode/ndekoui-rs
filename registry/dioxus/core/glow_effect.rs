use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{Transition, use_page_script};
use ndekoui_dioxus::use_prefers_reduced_motion;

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

const GLOW: &str = r#"
registerProperty('__ANGLE__', '<angle>', false, '0deg');
registerProperty('__COLOR__', '<color>', false, 'transparent');
registerProperty('__NEXT_COLOR__', '<color>', false, 'transparent');
const timing = __TIMING__;
for (const keyframes of __PLAN__) {
  const animation = element.animate(keyframes, timing);
  onClose(() => animation.cancel());
}
"#;

fn timing_of(mode: GlowEffectMode, duration: f64, transition: Option<Transition>) -> String {
    if let Some(transition) = transition {
        let duration_ms = transition.milliseconds();
        let easing = transition.css_timing().easing;
        return format!("{{ duration: {duration_ms}, easing: '{easing}', fill: 'both' }}");
    }
    let duration_ms = duration * MS_PER_SECOND;
    let direction = direction_of(mode);
    format!(
        "{{ duration: {duration_ms}, iterations: Infinity, direction: '{direction}', fill: 'both' }}"
    )
}

fn direction_of(mode: GlowEffectMode) -> &'static str {
    if mode == GlowEffectMode::Rotate {
        return "normal";
    }
    "alternate"
}

fn script_of(plan: &[String], timing: &str) -> String {
    let keyframes = plan.join(",");
    let plan = format!("[{keyframes}]");
    let source = GLOW.replace("__ANGLE__", ANGLE);
    let source = source.replace("__COLOR__", COLOR);
    let source = source.replace("__NEXT_COLOR__", NEXT_COLOR);
    let source = source.replace("__TIMING__", timing);
    source.replace("__PLAN__", &plan)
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
    #[props(into)] class: Option<String>,
    #[props(into)] style: Option<String>,
    #[props(into)] colors: Option<Vec<String>>,
    #[props(default)] mode: GlowEffectMode,
    #[props(default)] blur: GlowEffectBlur,
    transition: Option<Transition>,
    #[props(default = 1.0)] scale: f64,
    #[props(default = 5.0)] duration: f64,
) -> Element {
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let is_still = prefers_reduced_motion();
    let colors = colors.unwrap_or_else(|| DEFAULT_COLORS.map(str::to_string).to_vec());
    let mut plan = Vec::new();
    if !is_still {
        plan = keyframes_of(mode, &colors, scale);
    }
    let timing = timing_of(mode, duration, transition);
    let source = script_of(&plan, &timing);
    let page = use_page_script(&source, |_: bool| {});
    let mark = page.mark();
    let mut glow_style = frame_style_of(style, scale);
    let is_mounted = mark.is_some();
    if is_mounted {
        let background = background_of(mode, &colors);
        glow_style = format!("{glow_style};background:{background}");
    }
    let holds_first_frame = is_mounted && is_still;
    if holds_first_frame {
        let still = still_style_of(mode, &colors, scale);
        glow_style = format!("{glow_style};{still}");
    }
    let blur_class = blur_class_of(blur);
    let caller_class = class.unwrap_or_default();
    let glow_class = cn(&[GLOW_CLASS, SCALE_CLASS, &blur_class, &caller_class]);

    rsx! {
        div {
            style: glow_style,
            class: glow_class,
            "data-ndekoui-script": mark,
            onmounted: move |event| page.on_mounted(event),
        }
    }
}

use ndekoui_gpui::motion::{Glide, Transition};
use ndekoui_gpui::paint::{ConicGradient, RadialGradient, mix, transparent};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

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

const MS_PER_SECOND: f64 = 1000.0;

const FULL_TURN: f32 = 360.0;

/// The drawings of one turn. Each is drawn once, and two of them are mixed on each frame.
const TURN_STEPS: u32 = 36;

/// The drawings between two colours.
const COLOR_STEPS: u32 = 12;

const STILL_OPACITY: f32 = 0.5;

const BRIGHT_OPACITY: f32 = 0.8;

fn blur_of(blur: GlowEffectBlur) -> f32 {
    match blur {
        GlowEffectBlur::Softest => 4.0,
        GlowEffectBlur::Soft => 8.0,
        GlowEffectBlur::Medium => 12.0,
        GlowEffectBlur::Strong => 16.0,
        GlowEffectBlur::Stronger | GlowEffectBlur::Strongest => 24.0,
        GlowEffectBlur::None => 0.0,
        GlowEffectBlur::Pixels(radius) => radius as f32,
    }
}

fn default_colors() -> Vec<Hsla> {
    let theme = theme();
    vec![theme.primary, theme.info, theme.success, theme.warning]
}

fn spread_stops(colors: &[Hsla]) -> Vec<(Hsla, f32)> {
    let last = colors.len().saturating_sub(1).max(1) as f32;
    let stops = colors.iter().enumerate();
    stops
        .map(|(index, color)| (*color, index as f32 / last))
        .collect()
}

/// The two colours shown at one step of the walk through all of them.
fn color_pair(colors: &[Hsla], step: u32) -> (Hsla, Hsla) {
    let last = colors.len() - 1;
    let index = (step / COLOR_STEPS) as usize;
    let index = index.min(last);
    let after = (index + 1).min(last);
    let share = (step % COLOR_STEPS) as f32 / COLOR_STEPS as f32;
    let next_of = |place: usize| colors[(place + 1) % colors.len()];
    let shown = mix(colors[after], colors[index], share);
    let next = mix(next_of(after), next_of(index), share);
    (shown, next)
}

fn steps_of(mode: GlowEffectMode, colors: &[Hsla]) -> u32 {
    let gaps = colors.len().saturating_sub(1) as u32;
    match mode {
        GlowEffectMode::Rotate => TURN_STEPS,
        GlowEffectMode::Static => 0,
        _ => gaps * COLOR_STEPS,
    }
}

fn background_of(mode: GlowEffectMode, colors: &[Hsla], step: u32) -> Look {
    let look = Look::new();
    match mode {
        GlowEffectMode::Rotate => {
            let turn = step as f32 / TURN_STEPS as f32 * FULL_TURN;
            look.conic(ConicGradient::new(turn, spread_stops(colors)))
        }
        GlowEffectMode::Pulse | GlowEffectMode::Breathe => {
            let (shown, _) = color_pair(colors, step);
            look.radial(RadialGradient::new([(shown, 0.0), (transparent(), 1.0)]))
        }
        GlowEffectMode::ColorShift => {
            let (shown, next) = color_pair(colors, step);
            let stops = [(shown, 0.0), (next, 0.5), (shown, 1.0)];
            look.conic(ConicGradient::new(0.0, stops))
        }
        GlowEffectMode::FlowHorizontal => {
            let (shown, next) = color_pair(colors, step);
            look.gradient(90.0, &[(shown, 0.0), (next, 1.0)])
        }
        GlowEffectMode::Static => look.gradient(90.0, &spread_stops(colors)),
    }
}

/// How far the glow is on its way, from 0 to 1, and whether it still moves.
fn progress_of(
    mode: GlowEffectMode,
    duration: f64,
    transition: Option<&Transition>,
    started_at: f64,
) -> (f64, bool) {
    let elapsed = now_ms() - started_at;
    if let Some(transition) = transition {
        let is_over = elapsed >= transition.milliseconds();
        if is_over {
            return (1.0, false);
        }
        let glide = Glide::new(transition, 0.0, 1.0, 0.0);
        return (glide.sample(elapsed).value, true);
    }
    let laps = elapsed / (duration * MS_PER_SECOND);
    let done = laps.rem_euclid(1.0);
    let goes_back = mode != GlowEffectMode::Rotate && laps.rem_euclid(2.0) >= 1.0;
    if goes_back {
        return (1.0 - done, true);
    }
    (done, true)
}

/// 0 at both ends and 1 in the middle.
fn swell(progress: f64) -> f32 {
    let distance = (progress * 2.0 - 1.0).abs();
    (1.0 - distance) as f32
}

fn pose_look(mode: GlowEffectMode, scale: f32, swell: f32) -> Look {
    let look = Look::new().scale(scale);
    match mode {
        GlowEffectMode::Pulse => {
            let opacity = STILL_OPACITY + (BRIGHT_OPACITY - STILL_OPACITY) * swell;
            look.scale(scale * (1.0 + 0.1 * swell)).opacity(opacity)
        }
        GlowEffectMode::Breathe => look.scale(scale * (1.0 + 0.05 * swell)),
        _ => look,
    }
}

pub struct GlowEffect {
    key: Key,
    look: Look,
    style: Look,
    colors: Option<Vec<Hsla>>,
    mode: GlowEffectMode,
    blur: GlowEffectBlur,
    transition: Option<Transition>,
    scale: f64,
    duration: f64,
}

component!(GlowEffect);
ndekoui_gpui::default_new!(GlowEffect);

impl GlowEffect {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            style: Look::new(),
            colors: None,
            mode: GlowEffectMode::default(),
            blur: GlowEffectBlur::default(),
            transition: None,
            scale: 1.0,
            duration: 5.0,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn style(mut self, style: Look) -> Self {
        self.style = style;
        self
    }

    pub fn colors(mut self, colors: impl Into<Vec<Hsla>>) -> Self {
        self.colors = Some(colors.into());
        self
    }

    pub fn mode(mut self, mode: GlowEffectMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn blur(mut self, blur: GlowEffectBlur) -> Self {
        self.blur = blur;
        self
    }

    pub fn transition(mut self, transition: Transition) -> Self {
        self.transition = Some(transition);
        self
    }

    pub fn scale(mut self, scale: f64) -> Self {
        self.scale = scale;
        self
    }

    pub fn duration(mut self, duration: f64) -> Self {
        self.duration = duration;
        self
    }
}

impl RenderOnce for GlowEffect {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let started_at = use_hook(window, cx, now_ms);
        let reduces_motion = use_prefers_reduced_motion(cx);
        let mode = self.mode;
        let mut colors = self.colors.unwrap_or_default();
        if colors.is_empty() {
            colors = default_colors();
        }
        let transition = self.transition.as_ref();
        let is_still = reduces_motion || mode == GlowEffectMode::Static;
        let (mut progress, mut is_moving) =
            progress_of(mode, self.duration, transition, started_at);
        if is_still {
            progress = 0.0;
            is_moving = false;
        }
        if is_moving {
            window.request_animation_frame();
        }

        let place = progress * f64::from(steps_of(mode, &colors));
        let step = place.floor().max(0.0) as u32;
        let share = place.fract() as f32;
        let blur = px(blur_of(self.blur));
        let cover = Look::new().absolute().inset_0().size_full();
        let layer = |step: u32| cn([cover.clone(), background_of(mode, &colors, step).blur(blur)]);
        let shown = div().look(layer(step));
        let mut glow = div()
            .look(cn([
                cover.clone(),
                self.style,
                pose_look(mode, self.scale as f32, swell(progress)),
                self.look,
            ]))
            .child(shown);
        if is_moving {
            let next = layer(step + 1).opacity(share);
            glow = glow.child(div().look(next));
        }
        glow
    }
}

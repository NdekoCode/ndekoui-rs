use ndekoui_gpui::frames::use_running_time;
use ndekoui_gpui::letters::{LetterMove, Letters};
use ndekoui_gpui::look::color_var;
use ndekoui_gpui::prelude::*;

/// The light travels on an image 2.5 times as wide as the text: from a quarter of the text before its start to a
/// quarter after its end.
const LIGHT_START: f32 = -0.25;

const LIGHT_TRAVEL: f32 = 1.5;

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// The colour at a distance from the middle of the light, which fades to nothing at `spread`.
fn lit_color(base: Hsla, light: Hsla, distance: f32, spread: f32) -> Hsla {
    let is_lit = distance < spread;
    if !is_lit {
        return base;
    }
    let strength = 1.0 - distance / spread;
    base.blend(light.opacity(strength))
}

pub struct TextShimmer {
    key: Key,
    text: SharedString,
    look: Look,
    duration: f64,
    spread: f64,
}

component!(TextShimmer);
ndekoui_gpui::default_new!(TextShimmer);

impl TextShimmer {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: SharedString::default(),
            look: Look::new(),
            duration: 2.0,
            spread: 2.0,
        }
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn duration(mut self, duration: f64) -> Self {
        self.duration = duration;
        self
    }

    pub fn spread(mut self, spread: f64) -> Self {
        self.spread = spread;
        self
    }
}

impl RenderOnce for TextShimmer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = prefers_reduced_motion(cx);
        let elapsed = use_running_time(window, cx, !should_reduce_motion);
        let turns = elapsed / (self.duration * MILLISECONDS_PER_SECOND);
        let progress = turns.fract() as f32;
        let length = self.text.encode_utf16().count();
        let spread = length as f32 * self.spread as f32;
        let base = theme().muted_foreground;
        let light = theme().foreground;
        let tint = move |x: Pixels, width: Pixels| {
            let base = color_var("base-color", base);
            let light = color_var("base-gradient-color", light);
            let middle = width * (LIGHT_START + LIGHT_TRAVEL * progress);
            let distance = f32::from(x - middle).abs();
            lit_color(base, light, distance, spread)
        };
        let letters = Letters::new(self.text, Vec::new(), |_| LetterMove::REST).tint(tint);
        let look = Look::new().relative().w_fit();
        div().look(cn([look, self.look])).child(letters)
    }
}

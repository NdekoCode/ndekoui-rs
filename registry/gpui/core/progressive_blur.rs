use ndekoui_gpui::paint::transparent;
use ndekoui_gpui::prelude::*;

#[allow(dead_code, reason = "an app uses only some of the directions")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProgressiveBlurDirection {
    Top,
    Right,
    #[default]
    Bottom,
    Left,
}

impl ProgressiveBlurDirection {
    fn angle(self) -> f32 {
        match self {
            Self::Top => 0.0,
            Self::Right => 90.0,
            Self::Bottom => 180.0,
            Self::Left => 270.0,
        }
    }
}

const MIN_LAYERS: usize = 2;

/// The blur, in pixels, that a half solid veil stands for.
const HALF_VEIL_BLUR: f64 = 2.0;

fn blurs_of(blur_levels: &[f64], blur_layers: usize, blur_intensity: f64) -> Vec<f64> {
    if !blur_levels.is_empty() {
        return blur_levels.to_vec();
    }
    let layer_count = blur_layers.max(MIN_LAYERS);
    let layers = 0..layer_count;
    layers.map(|index| index as f64 * blur_intensity).collect()
}

/// GPUI cannot blur what is behind an element: each blurred band is a veil of the page colour,
/// denser where the blur is stronger.
fn veil_stops(blurs: &[f64]) -> Vec<(Hsla, f32)> {
    let band_count = blurs.len() + 1;
    let mut stops = vec![(transparent(), 0.0)];
    for (index, blur) in blurs.iter().enumerate() {
        let density = blur / (blur + HALF_VEIL_BLUR);
        let place = (index + 1) as f32 / band_count as f32;
        let color = theme().background.opacity(density as f32);
        stops.push((color, place));
    }
    let last = stops[blurs.len()].0;
    stops.push((last, 1.0));
    stops
}

pub struct ProgressiveBlur {
    key: Key,
    direction: ProgressiveBlurDirection,
    blur_layers: usize,
    look: Look,
    blur_intensity: f64,
    blur_levels: &'static [f64],
    layer_style: Look,
}

component!(ProgressiveBlur);
ndekoui_gpui::default_new!(ProgressiveBlur);

impl ProgressiveBlur {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            direction: ProgressiveBlurDirection::default(),
            blur_layers: 8,
            look: Look::new(),
            blur_intensity: 0.25,
            blur_levels: &[],
            layer_style: Look::new(),
        }
    }

    pub fn direction(mut self, direction: ProgressiveBlurDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn blur_layers(mut self, blur_layers: usize) -> Self {
        self.blur_layers = blur_layers;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn blur_intensity(mut self, blur_intensity: f64) -> Self {
        self.blur_intensity = blur_intensity;
        self
    }

    pub fn blur_levels(mut self, blur_levels: &'static [f64]) -> Self {
        self.blur_levels = blur_levels;
        self
    }

    pub fn layer_style(mut self, layer_style: Look) -> Self {
        self.layer_style = layer_style;
        self
    }
}

impl RenderOnce for ProgressiveBlur {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let blurs = blurs_of(self.blur_levels, self.blur_layers, self.blur_intensity);
        let veil = Look::new()
            .absolute()
            .inset_0()
            .rounded_inherit()
            .pointer_events_none()
            .gradient(self.direction.angle(), &veil_stops(&blurs));
        div()
            .look(cn([Look::new().relative(), self.look]))
            .child(div().look(cn([veil, self.layer_style])))
    }
}

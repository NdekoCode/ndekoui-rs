use dioxus::prelude::*;
use ndekoui_dioxus::cn;

/// The side of the box where the blur is strongest.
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
    /// The angle of the masks, in degrees.
    fn angle(self) -> u32 {
        match self {
            Self::Top => 0,
            Self::Right => 90,
            Self::Bottom => 180,
            Self::Left => 270,
        }
    }
}

/// The colours of a layer's mask: it shows between its two middle stops.
const MASK_COLORS: [&str; 4] = ["transparent", "black", "black", "transparent"];

const MIN_LAYERS: usize = 2;

const LAYER_CLASS: &str = "pointer-events-none absolute inset-0 rounded-[inherit]";

/// The blur of each layer, in pixels: `blur_levels`, or without them
/// `index * blur_intensity`.
fn blurs_of(blur_levels: &[f64], blur_layers: usize, blur_intensity: f64) -> Vec<f64> {
    if !blur_levels.is_empty() {
        return blur_levels.to_vec();
    }
    let layer_count = blur_layers.max(MIN_LAYERS);
    let mut blurs = Vec::with_capacity(layer_count);
    for index in 0..layer_count {
        let blur = index as f64 * blur_intensity;
        blurs.push(blur);
    }
    blurs
}

fn mask_of(index: usize, segment_size: f64, angle: u32) -> String {
    let mut stops = Vec::with_capacity(MASK_COLORS.len());
    for (offset, color) in MASK_COLORS.iter().enumerate() {
        let place = (index + offset) as f64;
        let position = place * segment_size;
        let percent = position * 100.0;
        stops.push(format!("{color} {percent}%"));
    }
    let joined = stops.join(", ");
    format!("linear-gradient({angle}deg, {joined})")
}

fn layer_look_of(blur: f64, mask: &str) -> String {
    format!(
        "mask-image:{mask};-webkit-mask-image:{mask};backdrop-filter:blur({blur}px);-webkit-backdrop-filter:blur({blur}px)"
    )
}

fn layer_style_of(look: &str, layer_style: Option<&str>) -> String {
    let Some(layer_style) = layer_style else {
        return look.to_string();
    };
    format!("{look};{layer_style}")
}

/// A blur that grows towards one side of its box, in layers each masked to
/// a band of it.
#[component]
pub fn ProgressiveBlur(
    /// The side where the blur is strongest.
    #[props(default)]
    direction: ProgressiveBlurDirection,
    /// How many layers the blur has, at least two.
    #[props(default = 8)]
    blur_layers: usize,
    #[props(into)] class: Option<String>,
    /// How much each layer blurs more than the last one, in pixels.
    #[props(default = 0.25)]
    blur_intensity: f64,
    /// The blur of each layer, in pixels, in place of `blur_layers` and
    /// `blur_intensity`.
    #[props(default)]
    blur_levels: &'static [f64],
    /// More inline styles for each layer, such as its opacity and the
    /// transition that moves it.
    #[props(into)]
    layer_style: Option<String>,
) -> Element {
    let blurs = blurs_of(blur_levels, blur_layers, blur_intensity);
    let band_count = blurs.len() + 1;
    let segment_size = 1.0 / band_count as f64;
    let angle = direction.angle();
    let mut layer_styles = Vec::with_capacity(blurs.len());
    for (index, blur) in blurs.into_iter().enumerate() {
        let mask = mask_of(index, segment_size, angle);
        let look = layer_look_of(blur, &mask);
        let style = layer_style_of(&look, layer_style.as_deref());
        layer_styles.push(style);
    }
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&["relative", &caller_class]);

    rsx! {
        div { "aria-hidden": "true", class: root_class,
            for (index , style) in layer_styles.into_iter().enumerate() {
                div { key: "{index}", class: LAYER_CLASS, style }
            }
        }
    }
}

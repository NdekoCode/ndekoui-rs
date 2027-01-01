use std::sync::Arc;

use gpui::{
    App, Bounds, Corners, Hsla, IntoElement, Pixels, RenderImage, RenderOnce, Rgba, Size, Styled,
    Window, canvas, px,
};

use ndekoui_gpui::theme::Theme;

const LIGHT_STRENGTH: f32 = 0.6;
const DARK_STRENGTH: f32 = 0.9;
const CHANNEL: f32 = 255.0;
const TOP_HEIGHT: Pixels = px(176.0);

fn hex(color: Hsla) -> String {
    let rgba = Rgba::from(color);
    let channel = |value: f32| (value * CHANNEL).round() as u8;
    let red = channel(rgba.r);
    let green = channel(rgba.g);
    let blue = channel(rgba.b);
    format!("#{red:02x}{green:02x}{blue:02x}")
}

/// GPUI has no radial gradient, grain or mask, but its SVG renderer has all three.
fn drawing(size: Size<Pixels>, ink: Hsla, strength: f32) -> String {
    let width = f32::from(size.width);
    let height = f32::from(size.height);
    let ink = hex(ink);
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">
<defs>
<radialGradient id="a" cx="0" cy="0" r="1" gradientTransform="translate(.1 0) scale(.75 1.3)">
<stop offset="0" stop-color="{ink}" stop-opacity=".62"/><stop offset=".72" stop-color="{ink}" stop-opacity="0"/>
</radialGradient>
<radialGradient id="b" cx="0" cy="0" r="1" gradientTransform="translate(.92 0) scale(.6 1.1)">
<stop offset="0" stop-color="{ink}" stop-opacity=".34"/><stop offset=".7" stop-color="{ink}" stop-opacity="0"/>
</radialGradient>
<linearGradient id="f" x1="0" y1="0" x2="0" y2="1">
<stop offset="0" stop-color="#fff"/><stop offset="1" stop-color="#fff" stop-opacity="0"/>
</linearGradient>
<filter id="g" x="0" y="0" width="1" height="1">
<feTurbulence type="fractalNoise" baseFrequency=".9" numOctaves="2" seed="11" stitchTiles="stitch"/>
<feColorMatrix values="0 0 0 0 1 0 0 0 0 1 0 0 0 0 1 2.4 0 0 0 -.45"/>
</filter>
<pattern id="p" width="180" height="180" patternUnits="userSpaceOnUse">
<rect width="180" height="180" filter="url(#g)"/>
</pattern>
<mask id="grain" maskUnits="userSpaceOnUse" x="0" y="0" width="{width}" height="{height}"><rect width="100%" height="100%" fill="url(#p)"/></mask>
<mask id="fade" maskUnits="userSpaceOnUse" x="0" y="0" width="{width}" height="{height}"><rect width="100%" height="100%" fill="url(#f)"/></mask>
</defs>
<g opacity="{strength}" mask="url(#fade)"><g mask="url(#grain)">
<rect width="100%" height="100%" fill="url(#b)"/><rect width="100%" height="100%" fill="url(#a)"/>
</g></g>
</svg>"##
    )
}

#[derive(PartialEq)]
struct Key {
    size: Size<Pixels>,
    ink: Hsla,
    is_dark: bool,
    scale: f32,
}

#[derive(Default)]
struct Drawn {
    key: Option<Key>,
    image: Option<Arc<RenderImage>>,
}

#[derive(IntoElement)]
pub struct Wash {
    color: Option<Hsla>,
    radius: Pixels,
}

impl Wash {
    pub fn new(radius: Pixels) -> Self {
        Self {
            color: None,
            radius,
        }
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

fn image_for(
    bounds: Bounds<Pixels>,
    ink: Hsla,
    is_dark: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<Arc<RenderImage>> {
    let scale = window.scale_factor();
    let key = Key {
        size: bounds.size,
        ink,
        is_dark,
        scale,
    };
    let drawn = window.use_keyed_state("wash", cx, |_, _| Drawn::default());
    let is_same = drawn.read(cx).key.as_ref() == Some(&key);
    if is_same {
        return drawn.read(cx).image.clone();
    }

    let strength = if is_dark {
        DARK_STRENGTH
    } else {
        LIGHT_STRENGTH
    };
    let svg = drawing(bounds.size, ink, strength);
    let renderer = cx.svg_renderer();
    let image = renderer.render_single_frame(svg.as_bytes(), scale).ok();
    let previous = drawn.update(cx, |drawn, _| {
        drawn.key = Some(key);
        std::mem::replace(&mut drawn.image, image.clone())
    });
    if let Some(previous) = previous {
        cx.drop_image(previous, Some(window));
    }
    image
}

impl RenderOnce for Wash {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let ink = self.color.unwrap_or(theme.primary);
        let is_dark = theme.is_dark;
        let radius = self.radius;
        canvas(
            move |bounds, window, cx| image_for(bounds, ink, is_dark, window, cx),
            move |bounds, image, window, _cx| {
                let Some(image) = image else {
                    return;
                };
                let corners = Corners {
                    top_left: radius,
                    top_right: radius,
                    ..Corners::default()
                };
                let painted = window.paint_image(bounds, bounds, corners, image, 0, false);
                debug_assert!(painted.is_ok());
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .w_full()
        .h(TOP_HEIGHT)
    }
}

#![allow(dead_code, reason = "a screen uses only some of the parts")]

use gpui::{KeyDownEvent, Role, Toggled, canvas, fill, linear_color_stop, linear_gradient, point};
use ndekoui_gpui::component;
use ndekoui_gpui::component::Key;
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::keyboard::web_key;
use ndekoui_gpui::paint::picture;
use ndekoui_gpui::pointer_area::{PointerSpot, PointerStep, use_pointer_area};
use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::slider::Slider;

const TO_TOP: f32 = 0.0;

const TO_RIGHT: f32 = 90.0;

const TRACK_HEIGHT: f32 = 12.0;

const CHECK_SIDE: f32 = 4.0;

const FINE_STEP: f64 = 0.01;

const LARGE_STEP: f64 = 0.1;

fn picker() -> Look {
    Look::new().flex().w_full().flex_col().gap(px(12.0))
}

fn area() -> Look {
    let theme = theme();
    Look::new()
        .relative()
        .h(px(144.0))
        .w_full()
        .cursor_crosshair()
        .rounded(theme.radius_lg)
        .select_none()
        .focus_visible(|look| look.ring(px(3.0), theme.ring.opacity(0.3)))
}

/// White to the full colour from left to right, then black from the bottom.
fn area_paint(color: Color) -> impl IntoElement {
    let full = Color::new(color.hue, 1.0, 1.0).paint();
    let radius = theme().radius_lg;
    let painted = canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let start = linear_color_stop(white(), 0.0);
            let end = linear_color_stop(full, 1.0);
            let tint = linear_gradient(TO_RIGHT, start, end);
            let bottom = linear_color_stop(black(), 0.0);
            let top = linear_color_stop(transparent_black(), 1.0);
            let shade = linear_gradient(TO_TOP, bottom, top);
            window.paint_quad(fill(bounds, tint).corner_radii(radius));
            window.paint_quad(fill(bounds, shade).corner_radii(radius));
        },
    );
    painted.absolute().inset_0()
}

fn area_thumb(color: Color) -> Look {
    let left = color.saturation as f32;
    let top = 1.0 - color.value as f32;
    let line = BoxShadow {
        color: black().opacity(0.25),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius: px(1.0),
        inset: false,
    };
    let under = BoxShadow {
        color: black().opacity(0.3),
        offset: point(px(0.0), px(1.0)),
        blur_radius: px(3.0),
        spread_radius: px(0.0),
        inset: false,
    };
    Look::new()
        .absolute()
        .left(relative(left))
        .top(relative(top))
        .size(px(16.0))
        .translate(relative(-0.5), relative(-0.5))
        .rounded_full()
        .border_2()
        .border_color(white())
        .bg(color.with_alpha(1.0).paint())
        .shadow_css(&[line, under])
}

fn track() -> Look {
    Look::new().h(px(TRACK_HEIGHT)).bg(transparent_black())
}

fn hue_track() -> Look {
    let stops = [0.0, 60.0, 120.0, 180.0, 240.0, 300.0, 360.0];
    let stops = stops.map(|hue| {
        let color = Color::new(hue, 1.0, 1.0);
        let share = hue / 360.0;
        (color.paint(), share as f32)
    });
    track().gradient(TO_RIGHT, &stops)
}

fn alpha_track(color: Color) -> Look {
    let clear = color.with_alpha(0.0).paint();
    let solid = color.with_alpha(1.0).paint();
    track().gradient(TO_RIGHT, &[(clear, 0.0), (solid, 1.0)])
}

fn hidden_indicator() -> Look {
    Look::new().opacity(0.0)
}

fn swatch(color: Color) -> Look {
    let theme = theme();
    let ring = theme.ring;
    let ground = theme.card;
    Look::new()
        .relative()
        .flex()
        .size(px(28.0))
        .flex_none()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme.radius_md)
        .text_color(color.ink_paint())
        .ring(theme.hairline, theme.foreground.opacity(0.15))
        .transition(Moves::MOVE | Moves::SHADOW, 150, Curve::OutStrong)
        .active(|look| look.scale(0.94))
        .focus_visible(|look| look.ring(px(2.0), ring).ring_offset(px(2.0), ground))
        .motion_reduce(|look| look.no_transition())
        .svg_look(|look| look.size(px(14.0)))
}

fn check_mark() -> Look {
    Look::new()
        .relative()
        .transition(Moves::OPACITY | Moves::MOVE, 150, Curve::Default)
        .starting(|look| look.scale(0.6).opacity(0.0))
        .motion_reduce(|look| look.no_transition())
}

/// The small squares seen through a clear colour, with `paint` over them.
fn checker(color: Color, radius: f32) -> impl IntoElement {
    let [red, green, blue] = theme_ink();
    let [paint_red, paint_green, paint_blue] = color.rgb();
    let alpha = color.alpha;
    picture(move |size, _| {
        let width = f32::from(size.width);
        let height = f32::from(size.height);
        let side = CHECK_SIDE;
        let cell = side * 2.0;
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\"><defs><pattern id=\"c\" width=\"{cell}\" height=\"{cell}\" patternUnits=\"userSpaceOnUse\"><path d=\"M{side} 0h{side}v{side}h-{side}zM0 {side}h{side}v{side}h-{side}z\" fill=\"rgb({red},{green},{blue})\" fill-opacity=\"0.18\"/></pattern></defs><rect width=\"{width}\" height=\"{height}\" rx=\"{radius}\" fill=\"url(#c)\"/><rect width=\"{width}\" height=\"{height}\" rx=\"{radius}\" fill=\"rgb({paint_red},{paint_green},{paint_blue})\" fill-opacity=\"{alpha:.3}\"/></svg>"
        )
    })
    .absolute()
    .inset_0()
}

fn theme_ink() -> [u8; 3] {
    let ink = gpui::Rgba::from(theme().foreground);
    [ink.r, ink.g, ink.b].map(|part| byte_of(f64::from(part)))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub hue: f64,
    pub saturation: f64,
    pub value: f64,
    pub alpha: f64,
}

impl Color {
    pub const fn new(hue: f64, saturation: f64, value: f64) -> Self {
        Self {
            hue,
            saturation,
            value,
            alpha: 1.0,
        }
    }

    pub fn from_rgb(red: u8, green: u8, blue: u8) -> Self {
        let red = f64::from(red) / 255.0;
        let green = f64::from(green) / 255.0;
        let blue = f64::from(blue) / 255.0;
        let highest = red.max(green).max(blue);
        let lowest = red.min(green).min(blue);
        let spread = highest - lowest;
        let hue = hue_of([red, green, blue], highest, spread);
        let saturation = share_of(spread, highest);
        Self::new(hue, saturation, highest)
    }

    pub fn from_hsl(hue: f64, saturation: f64, lightness: f64) -> Self {
        let room = lightness.min(1.0 - lightness);
        let value = lightness + saturation * room;
        let rest = value - lightness;
        let share = share_of(rest, value);
        Self::new(hue.rem_euclid(360.0), 2.0 * share, value)
    }

    pub fn parse(text: &str) -> Option<Self> {
        let trimmed = text.trim();
        let digits = trimmed.strip_prefix('#').unwrap_or(trimmed);
        let is_hex = digits.chars().all(|digit| digit.is_ascii_hexdigit());
        if !is_hex {
            return None;
        }
        let full = full_digits_of(digits)?;
        let red = channel_at(&full, 0)?;
        let green = channel_at(&full, 2)?;
        let blue = channel_at(&full, 4)?;
        let alpha = channel_at(&full, 6)?;
        let color = Self::from_rgb(red, green, blue);
        Some(color.with_alpha(f64::from(alpha) / 255.0))
    }

    pub fn with_alpha(self, alpha: f64) -> Self {
        Self { alpha, ..self }
    }

    pub fn with_hue(self, hue: f64) -> Self {
        Self { hue, ..self }
    }

    pub fn rgb(self) -> [u8; 3] {
        let chroma = self.value * self.saturation;
        let sector = self.hue.rem_euclid(360.0) / 60.0;
        let slope = (sector % 2.0 - 1.0).abs();
        let middle = chroma * (1.0 - slope);
        let base = self.value - chroma;
        let parts = match sector as u8 {
            0 => [chroma, middle, 0.0],
            1 => [middle, chroma, 0.0],
            2 => [0.0, chroma, middle],
            3 => [0.0, middle, chroma],
            4 => [middle, 0.0, chroma],
            _ => [chroma, 0.0, middle],
        };
        parts.map(|part| byte_of(part + base))
    }

    pub fn hsl(self) -> [f64; 3] {
        let lightness = self.value * (1.0 - self.saturation / 2.0);
        let room = lightness.min(1.0 - lightness);
        let saturation = share_of(self.value - lightness, room);
        [self.hue, saturation, lightness]
    }

    pub fn hex(self) -> String {
        let [red, green, blue] = self.rgb();
        let solid = format!("#{red:02X}{green:02X}{blue:02X}");
        if self.alpha >= 1.0 {
            return solid;
        }
        let alpha = byte_of(self.alpha);
        format!("{solid}{alpha:02X}")
    }

    pub fn css(self) -> String {
        let [red, green, blue] = self.rgb();
        let alpha = self.alpha;
        format!("rgb({red} {green} {blue} / {alpha:.3})")
    }

    pub fn luminance(self) -> f64 {
        let [red, green, blue] = self.rgb().map(linear_of);
        0.2126 * red + 0.7152 * green + 0.0722 * blue
    }

    pub fn contrast_with(self, other: Self) -> f64 {
        let own = self.luminance();
        let theirs = other.luminance();
        let lighter = own.max(theirs) + 0.05;
        let darker = own.min(theirs) + 0.05;
        lighter / darker
    }

    pub fn ink(self) -> &'static str {
        if self.luminance() > 0.179 {
            return "#000000";
        }
        "#FFFFFF"
    }

    /// The colour as GPUI paints it.
    pub fn paint(self) -> Hsla {
        let [red, green, blue] = self.rgb().map(|channel| f32::from(channel) / 255.0);
        let color = gpui::Rgba {
            r: red,
            g: green,
            b: blue,
            a: self.alpha as f32,
        };
        color.into()
    }

    fn ink_paint(self) -> Hsla {
        if self.luminance() > 0.179 {
            return black();
        }
        white()
    }
}

fn hue_of(channels: [f64; 3], highest: f64, spread: f64) -> f64 {
    if spread == 0.0 {
        return 0.0;
    }
    let [red, green, blue] = channels;
    if highest == red {
        let turn = (green - blue) / spread;
        return 60.0 * turn.rem_euclid(6.0);
    }
    if highest == green {
        let turn = (blue - red) / spread;
        return 60.0 * (turn + 2.0);
    }
    let turn = (red - green) / spread;
    60.0 * (turn + 4.0)
}

fn share_of(part: f64, whole: f64) -> f64 {
    if whole <= 0.0 {
        return 0.0;
    }
    part / whole
}

fn byte_of(part: f64) -> u8 {
    let scaled = part * 255.0;
    scaled.round().clamp(0.0, 255.0) as u8
}

fn linear_of(channel: u8) -> f64 {
    let part = f64::from(channel) / 255.0;
    if part <= 0.04045 {
        return part / 12.92;
    }
    let lifted = (part + 0.055) / 1.055;
    lifted.powf(2.4)
}

fn full_digits_of(digits: &str) -> Option<String> {
    let doubled = || digits.chars().flat_map(|digit| [digit, digit]);
    match digits.len() {
        3 => Some(doubled().chain("FF".chars()).collect()),
        4 => Some(doubled().collect()),
        6 => Some(format!("{digits}FF")),
        8 => Some(digits.to_string()),
        _ => None,
    }
}

fn channel_at(digits: &str, start: usize) -> Option<u8> {
    let pair = digits.get(start..start + 2)?;
    u8::from_str_radix(pair, 16).ok()
}

fn percent_of(share: f64) -> f64 {
    (share * 100.0).round()
}

fn area_text_of(color: Color) -> String {
    let saturation = percent_of(color.saturation);
    let brightness = percent_of(color.value);
    format!("Saturation {saturation} percent, brightness {brightness} percent")
}

fn step_of(is_large: bool) -> f64 {
    if is_large {
        return LARGE_STEP;
    }
    FINE_STEP
}

fn placed_at(color: Color, x: f64, y: f64) -> Color {
    Color {
        saturation: x.clamp(0.0, 1.0),
        value: 1.0 - y.clamp(0.0, 1.0),
        ..color
    }
}

fn moved_by_key(color: Color, key: &str, is_large: bool) -> Option<Color> {
    let step = step_of(is_large);
    let x = color.saturation;
    let y = 1.0 - color.value;
    match key {
        "ArrowRight" => Some(placed_at(color, x + step, y)),
        "ArrowLeft" => Some(placed_at(color, x - step, y)),
        "ArrowUp" => Some(placed_at(color, x, y - step)),
        "ArrowDown" => Some(placed_at(color, x, y + step)),
        "Home" => Some(placed_at(color, 0.0, y)),
        "End" => Some(placed_at(color, 1.0, y)),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorFormat {
    #[default]
    Hex,
    Rgb,
    Hsl,
}

impl ColorFormat {
    fn id(self) -> &'static str {
        match self {
            Self::Hex => "hex",
            Self::Rgb => "rgb",
            Self::Hsl => "hsl",
        }
    }

    fn of(id: &str) -> Self {
        match id {
            "rgb" => Self::Rgb,
            "hsl" => Self::Hsl,
            _ => Self::Hex,
        }
    }

    fn labels(self) -> &'static [&'static str] {
        match self {
            Self::Hex => &["Hex"],
            Self::Rgb => &["Red", "Green", "Blue"],
            Self::Hsl => &["Hue", "Saturation", "Lightness"],
        }
    }

    pub fn texts(self, color: Color) -> Vec<String> {
        match self {
            Self::Hex => vec![color.hex()],
            Self::Rgb => color.rgb().iter().map(u8::to_string).collect(),
            Self::Hsl => {
                let [hue, saturation, lightness] = color.hsl();
                let hue = hue.round();
                let saturation = percent_of(saturation);
                let lightness = percent_of(lightness);
                vec![
                    hue.to_string(),
                    saturation.to_string(),
                    lightness.to_string(),
                ]
            }
        }
    }

    fn changed(self, color: Color, index: usize, text: &str) -> Option<Color> {
        match self {
            Self::Hex => Color::parse(text),
            Self::Rgb => {
                let channel = text.trim().parse::<u8>().ok()?;
                let mut channels = color.rgb();
                let place = channels.get_mut(index)?;
                *place = channel;
                let [red, green, blue] = channels;
                Some(Color::from_rgb(red, green, blue).with_alpha(color.alpha))
            }
            Self::Hsl => {
                let number = text.trim().parse::<f64>().ok()?;
                let is_hue = index == 0;
                let highest = highest_of(is_hue);
                let is_in_range = (0.0..=highest).contains(&number);
                if !is_in_range {
                    return None;
                }
                let mut parts = color.hsl();
                let place = parts.get_mut(index)?;
                *place = part_of(is_hue, number);
                let [hue, saturation, lightness] = parts;
                Some(Color::from_hsl(hue, saturation, lightness).with_alpha(color.alpha))
            }
        }
    }
}

fn highest_of(is_hue: bool) -> f64 {
    if is_hue {
        return 360.0;
    }
    100.0
}

fn part_of(is_hue: bool, number: f64) -> f64 {
    if is_hue {
        return number;
    }
    number / 100.0
}

fn format_segments() -> Vec<Segment> {
    vec![
        Segment::new("hex", "Hex"),
        Segment::new("rgb", "RGB"),
        Segment::new("hsl", "HSL"),
    ]
}

fn is_same_paint(color: Color, text: &str) -> bool {
    Color::parse(text).is_some_and(|other| other.hex() == color.hex())
}

pub struct ColorArea {
    key: Key,
    value: Color,
    on_value_change: Option<EventHandler<Color>>,
    look: Look,
}

component!(ColorArea);
ndekoui_gpui::default_new!(ColorArea);

impl ColorArea {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: Color::new(0.0, 0.0, 0.0),
            on_value_change: None,
            look: Look::new(),
        }
    }

    pub fn value(mut self, value: Color) -> Self {
        self.value = value;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(Color) + 'static) -> Self {
        self.on_value_change = Some(EventHandler::new(on_value_change));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ColorArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let held = use_pointer_area(window, cx);
        let value = self.value;
        let saturation = percent_of(value.saturation);
        let place = self.on_value_change.clone();
        let place = move |step: PointerStep, spot: PointerSpot| {
            let is_placing = matches!(step, PointerStep::Press | PointerStep::Drag);
            let Some(on_value_change) = place.as_ref().filter(|_| is_placing) else {
                return;
            };
            on_value_change.call(placed_at(value, spot.share_x(), spot.share_y()));
        };
        let on_value_change = self.on_value_change;
        let press_key = move |event: &KeyDownEvent, _: &mut Window, cx: &mut App| {
            let is_large = event.keystroke.modifiers.shift;
            let key = web_key(&event.keystroke);
            let Some(moved) = moved_by_key(value, &key, is_large) else {
                return;
            };
            cx.stop_propagation();
            if let Some(on_value_change) = &on_value_change {
                on_value_change.call(moved);
            }
        };
        div()
            .id("color-area")
            .role(Role::Slider)
            .aria_label("Saturation and brightness")
            .aria_min_numeric_value(0.0)
            .aria_max_numeric_value(100.0)
            .aria_numeric_value(saturation)
            .aria_value(area_text_of(value))
            .focusable()
            .tab_index(0)
            .on_key_down(press_key)
            .look(cn([area(), self.look]))
            .child(area_paint(value))
            .child(div().look(area_thumb(value)))
            .child(held.layer(place))
    }
}

pub struct HueSlider {
    key: Key,
    value: Color,
    on_value_change: Option<EventHandler<Color>>,
}

component!(HueSlider);
ndekoui_gpui::default_new!(HueSlider);

impl HueSlider {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: Color::new(0.0, 0.0, 0.0),
            on_value_change: None,
        }
    }

    pub fn value(mut self, value: Color) -> Self {
        self.value = value;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(Color) + 'static) -> Self {
        self.on_value_change = Some(EventHandler::new(on_value_change));
        self
    }
}

impl RenderOnce for HueSlider {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let value = self.value;
        let change = move |next: Vec<f64>| {
            let Some(hue) = next.first() else {
                return;
            };
            if let Some(on_value_change) = &self.on_value_change {
                on_value_change.call(value.with_hue(*hue));
            }
        };
        Slider::new()
            .track_look(hue_track())
            .indicator_look(hidden_indicator())
            .value(vec![value.hue])
            .max(359.0)
            .thumb_labels(vec!["Hue".to_string()])
            .on_value_change(change)
    }
}

pub struct AlphaSlider {
    key: Key,
    value: Color,
    on_value_change: Option<EventHandler<Color>>,
}

component!(AlphaSlider);
ndekoui_gpui::default_new!(AlphaSlider);

impl AlphaSlider {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: Color::new(0.0, 0.0, 0.0),
            on_value_change: None,
        }
    }

    pub fn value(mut self, value: Color) -> Self {
        self.value = value;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(Color) + 'static) -> Self {
        self.on_value_change = Some(EventHandler::new(on_value_change));
        self
    }
}

impl RenderOnce for AlphaSlider {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let value = self.value;
        let change = move |next: Vec<f64>| {
            let Some(percent) = next.first() else {
                return;
            };
            if let Some(on_value_change) = &self.on_value_change {
                on_value_change.call(value.with_alpha(percent / 100.0));
            }
        };
        let slider = Slider::new()
            .track_look(alpha_track(value))
            .indicator_look(hidden_indicator())
            .value(vec![percent_of(value.alpha)])
            .thumb_labels(vec!["Opacity".to_string()])
            .on_value_change(change);
        let clear = Color::new(0.0, 0.0, 0.0).with_alpha(0.0);
        let squares = div()
            .absolute()
            .top(relative(0.5))
            .left_0()
            .right_0()
            .mt(px(-TRACK_HEIGHT / 2.0))
            .h(px(TRACK_HEIGHT))
            .child(checker(clear, TRACK_HEIGHT / 2.0));
        div().relative().child(squares).child(slider)
    }
}

struct DraftField {
    key: Key,
    label: &'static str,
    text: String,
    accept: Callback<String, bool>,
}

component!(DraftField);

impl RenderOnce for DraftField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let draft = use_signal(window, cx, || None::<String>);
        let is_refused = use_signal(window, cx, || false);
        let shown = draft.get().unwrap_or(self.text);
        let settle = move || {
            draft.set(None);
            is_refused.set(false);
        };
        let accept = self.accept;
        let label_look = Look::new()
            .truncate()
            .text_xs()
            .font_weight(FontWeight::NORMAL)
            .text_color(theme().muted_foreground);
        let field_look = Look::new().min_w_0().flex_1().gap(px(4.0));
        let input = Input::new()
            .look(Look::new().tabular())
            .value(shown)
            .on_value_change(move |next: String| {
                draft.set(Some(next.clone()));
                let is_accepted = accept.call(next);
                is_refused.set(!is_accepted);
            })
            .on_blur(move |()| settle())
            .on_key_down(move |event: KeyDownEvent| {
                let is_enter = web_key(&event.keystroke) == "Enter";
                if is_enter {
                    settle();
                }
            });
        Field::new()
            .invalid(is_refused.get())
            .look(field_look)
            .child(FieldLabel::new().look(label_look).child(self.label))
            .child(input)
    }
}

pub struct ColorFields {
    key: Key,
    value: Color,
    on_value_change: Option<EventHandler<Color>>,
}

component!(ColorFields);
ndekoui_gpui::default_new!(ColorFields);

impl ColorFields {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: Color::new(0.0, 0.0, 0.0),
            on_value_change: None,
        }
    }

    pub fn value(mut self, value: Color) -> Self {
        self.value = value;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(Color) + 'static) -> Self {
        self.on_value_change = Some(EventHandler::new(on_value_change));
        self
    }
}

impl RenderOnce for ColorFields {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let format = use_signal(window, cx, ColorFormat::default);
        let current = format.get();
        let value = self.value;
        let texts = current.texts(value);
        let labels = current.labels().iter().copied();
        let fields = labels.zip(texts).enumerate();
        let fields = fields.map(|(index, (label, text))| {
            let on_value_change = self.on_value_change.clone();
            let accept = move |text: String| {
                let Some(next) = current.changed(value, index, &text) else {
                    return false;
                };
                if let Some(on_value_change) = &on_value_change {
                    on_value_change.call(next);
                }
                true
            };
            DraftField {
                key: Key::here().named(label),
                label,
                text,
                accept: Callback::from(accept),
            }
        });
        let formats = Segments::new()
            .label("Color format")
            .value(current.id())
            .segments(format_segments())
            .on_value_change(move |id: String| format.set(ColorFormat::of(&id)));
        let row = div().flex().gap(px(8.0)).children(fields);
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(formats)
            .child(row)
    }
}

pub struct ColorSwatch {
    key: Key,
    color: SharedString,
    is_selected: bool,
    on_pick: Option<EventHandler<Color>>,
    label: Option<SharedString>,
    look: Look,
}

component!(ColorSwatch);
ndekoui_gpui::default_new!(ColorSwatch);

impl ColorSwatch {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            color: SharedString::default(),
            is_selected: false,
            on_pick: None,
            label: None,
            look: Look::new(),
        }
    }

    pub fn color(mut self, color: impl Into<SharedString>) -> Self {
        self.color = color.into();
        self
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(Color) + 'static) -> Self {
        self.on_pick = Some(EventHandler::new(on_pick));
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ColorSwatch {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Some(parsed) = Color::parse(&self.color) else {
            return div().into_any_element();
        };
        let use_label = SharedString::from(format!("Use {}", self.color));
        let label = self.label.unwrap_or(use_label);
        let on_pick = self.on_pick;
        let pressed = Toggled::from(self.is_selected);
        let radius = f32::from(theme().radius_md);
        let mark = self
            .is_selected
            .then(|| CheckIcon::new().look(check_mark()));
        div()
            .id("swatch")
            .role(Role::Button)
            .aria_label(label)
            .aria_toggled(pressed)
            .focusable()
            .tab_index(0)
            .on_click(move |_, _, _| {
                if let Some(on_pick) = &on_pick {
                    on_pick.call(parsed);
                }
            })
            .look(cn([swatch(parsed), self.look]))
            .child(checker(parsed, radius))
            .children(mark)
            .into_any_element()
    }
}

pub struct ColorSwatches {
    key: Key,
    colors: Vec<String>,
    value: Color,
    on_pick: Option<EventHandler<Color>>,
    label: SharedString,
}

component!(ColorSwatches);
ndekoui_gpui::default_new!(ColorSwatches);

impl ColorSwatches {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            colors: Vec::new(),
            value: Color::new(0.0, 0.0, 0.0),
            on_pick: None,
            label: "Swatches".into(),
        }
    }

    pub fn colors(mut self, colors: Vec<String>) -> Self {
        self.colors = colors;
        self
    }

    pub fn value(mut self, value: Color) -> Self {
        self.value = value;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(Color) + 'static) -> Self {
        self.on_pick = Some(EventHandler::new(on_pick));
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for ColorSwatches {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let value = self.value;
        let on_pick = self.on_pick;
        let swatches = self.colors.into_iter().map(|color| {
            let on_pick = on_pick.clone();
            ColorSwatch::new()
                .key(color.clone())
                .is_selected(is_same_paint(value, &color))
                .color(color)
                .on_pick(move |picked| {
                    if let Some(on_pick) = &on_pick {
                        on_pick.call(picked);
                    }
                })
        });
        let swatches: Vec<ColorSwatch> = swatches.collect();
        div()
            .id("swatches")
            .role(Role::Group)
            .aria_label(self.label)
            .flex()
            .flex_wrap()
            .gap(px(8.0))
            .children(swatches)
    }
}

pub struct ColorPicker {
    key: Key,
    value: Color,
    on_value_change: Option<EventHandler<Color>>,
    swatches: Vec<String>,
    show_alpha: bool,
    show_fields: bool,
    look: Look,
}

component!(ColorPicker);
ndekoui_gpui::default_new!(ColorPicker);

impl ColorPicker {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: Color::new(0.0, 0.0, 0.0),
            on_value_change: None,
            swatches: Vec::new(),
            show_alpha: true,
            show_fields: true,
            look: Look::new(),
        }
    }

    pub fn value(mut self, value: Color) -> Self {
        self.value = value;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(Color) + 'static) -> Self {
        self.on_value_change = Some(EventHandler::new(on_value_change));
        self
    }

    pub fn swatches(mut self, swatches: Vec<String>) -> Self {
        self.swatches = swatches;
        self
    }

    pub fn show_alpha(mut self, show_alpha: bool) -> Self {
        self.show_alpha = show_alpha;
        self
    }

    pub fn show_fields(mut self, show_fields: bool) -> Self {
        self.show_fields = show_fields;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ColorPicker {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let value = self.value;
        let has_swatches = !self.swatches.is_empty();
        let on_value_change = self.on_value_change;
        let change = Callback::from(move |next: Color| {
            if let Some(on_value_change) = &on_value_change {
                on_value_change.call(next);
            }
        });
        let change_area = change.clone();
        let change_hue = change.clone();
        let change_alpha = change.clone();
        let change_fields = change.clone();
        let area = ColorArea::new()
            .value(value)
            .on_value_change(move |next| change_area.call(next));
        let hue = HueSlider::new()
            .value(value)
            .on_value_change(move |next| change_hue.call(next));
        let alpha = AlphaSlider::new()
            .value(value)
            .on_value_change(move |next| change_alpha.call(next));
        let fields = ColorFields::new()
            .value(value)
            .on_value_change(move |next| change_fields.call(next));
        let swatches = ColorSwatches::new()
            .colors(self.swatches)
            .value(value)
            .on_pick(move |picked| change.call(picked));
        let sliders = div()
            .px(px(8.0))
            .child(hue)
            .children(self.show_alpha.then_some(alpha));
        div()
            .look(cn([picker(), self.look]))
            .child(area)
            .child(sliders)
            .children(self.show_fields.then_some(fields))
            .children(has_swatches.then_some(swatches))
    }
}

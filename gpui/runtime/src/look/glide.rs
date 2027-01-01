//! Transitions: each value of a look glides from where it is to where the look now puts it.

use gpui::{
    AbsoluteLength, BoxShadow, DefiniteLength, Fill, Hsla, Length, Pixels, StyleRefinement, px,
    relative,
};

use super::curve::Curve;
use super::moves::Moves;
use super::{Extra, Look};
use crate::paint::Layer;
use crate::paint::color::between;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Prop {
    Text,
    Background,
    Border,
    Fill,
    Stroke,
    Layers,
    RingColor,
    RingOffsetColor,
    InsetRingColor,
    OutlineColor,
    DecorationColor,
    RingWidth,
    RingOffset,
    InsetRing,
    OutlineWidth,
    Shadows,
    Opacity,
    X,
    Y,
    XOffset,
    YOffset,
    Clip,
    ScaleX,
    ScaleY,
    Rotate,
    Blur,
    StrokeWidth,
    StrokeOffset,
    Grow,
    FontSize,
    Size(Side2),
    MinSize(Side2),
    MaxSize(Side2),
    Gap(Side2),
    Inset(Side4),
    Margin(Side4),
    Padding(Side4),
    Corner(Side4),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side2 {
    Width,
    Height,
}

/// The four sides, or the four corners from the top left, clockwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side4 {
    First,
    Second,
    Third,
    Fourth,
}

const BOTH: [Side2; 2] = [Side2::Width, Side2::Height];
const ALL: [Side4; 4] = [Side4::First, Side4::Second, Side4::Third, Side4::Fourth];

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    Color(Hsla),
    Number(f32),
    Length(Length),
    Shadows(Vec<BoxShadow>),
    Layers(Vec<Layer>),
    Clip([f32; 4]),
}

type Values = Vec<(Prop, Value)>;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Pace {
    pub moves: Moves,
    pub ms: u64,
    pub delay: u64,
    pub curve: Curve,
}

struct Glide {
    prop: Prop,
    from: Value,
    to: Value,
    start: f64,
    pace: Pace,
}

#[derive(Default)]
pub(crate) struct Glides {
    all: Vec<Glide>,
    is_known: bool,
}

impl Prop {
    fn moves(self) -> Moves {
        match self {
            Self::Text
            | Self::Background
            | Self::Border
            | Self::Fill
            | Self::Stroke
            | Self::DecorationColor
            | Self::Layers => Moves::COLORS,
            Self::RingColor
            | Self::RingOffsetColor
            | Self::InsetRingColor
            | Self::OutlineColor
            | Self::RingWidth
            | Self::RingOffset
            | Self::InsetRing
            | Self::OutlineWidth
            | Self::Shadows => Moves::SHADOW,
            Self::Opacity => Moves::OPACITY,
            Self::X
            | Self::Y
            | Self::XOffset
            | Self::YOffset
            | Self::ScaleX
            | Self::ScaleY
            | Self::Rotate
            | Self::Blur => Moves::MOVE,
            _ => Moves::SIZE,
        }
    }

    /// The value of a property nobody set, when it can glide from there.
    fn rest(self, other: &Value) -> Option<Value> {
        let value = match (self, other) {
            (Self::Text, _) => return None,
            (_, Value::Color(color)) => Value::Color(color.alpha(0.0)),
            (Self::Shadows, _) => Value::Shadows(Vec::new()),
            (Self::Clip, _) => Value::Clip([0.0; 4]),
            (Self::Opacity | Self::ScaleX | Self::ScaleY, _) => Value::Number(1.0),
            (Self::X | Self::Y, _) => Value::Length(px(0.0).into()),
            (
                Self::RingWidth
                | Self::RingOffset
                | Self::InsetRing
                | Self::OutlineWidth
                | Self::XOffset
                | Self::YOffset
                | Self::Rotate
                | Self::Blur
                | Self::StrokeOffset
                | Self::Grow,
                _,
            ) => Value::Number(0.0),
            (Self::Padding(_) | Self::Margin(_) | Self::Gap(_) | Self::Corner(_), _) => {
                Value::Length(px(0.0).into())
            }
            _ => return None,
        };
        Some(value)
    }
}

fn lerp(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

fn lerp_px(from: Pixels, to: Pixels, share: f32) -> Pixels {
    from + (to - from) * share
}

fn lerp_length(from: Length, to: Length, share: f32, rem: Pixels) -> Length {
    let (Length::Definite(from), Length::Definite(to)) = (from, to) else {
        return to;
    };
    match (from, to) {
        (DefiniteLength::Absolute(from), DefiniteLength::Absolute(to)) => {
            lerp_px(from.to_pixels(rem), to.to_pixels(rem), share).into()
        }
        (DefiniteLength::Fraction(from), DefiniteLength::Fraction(to)) => {
            relative(lerp(from, to, share)).into()
        }
        // Zero is zero in any unit.
        (DefiniteLength::Fraction(from), DefiniteLength::Absolute(to))
            if to.to_pixels(rem) == px(0.0) =>
        {
            relative(lerp(from, 0.0, share)).into()
        }
        (DefiniteLength::Absolute(from), DefiniteLength::Fraction(to))
            if from.to_pixels(rem) == px(0.0) =>
        {
            relative(lerp(0.0, to, share)).into()
        }
        _ => to.into(),
    }
}

fn clear(shadow: &BoxShadow) -> BoxShadow {
    BoxShadow {
        color: shadow.color.alpha(0.0),
        offset: Default::default(),
        blur_radius: px(0.0),
        spread_radius: px(0.0),
        inset: shadow.inset,
    }
}

fn lerp_shadows(from: &[BoxShadow], to: &[BoxShadow], share: f32) -> Vec<BoxShadow> {
    let count = from.len().max(to.len());
    let mut shadows = Vec::with_capacity(count);
    for index in 0..count {
        let end = to.get(index).cloned();
        let start = from.get(index).cloned();
        let (start, end) = match (start, end) {
            (Some(start), Some(end)) => (start, end),
            (Some(start), None) => (start.clone(), clear(&start)),
            (None, Some(end)) => (clear(&end), end),
            (None, None) => continue,
        };
        let is_same_kind = start.inset == end.inset;
        if !is_same_kind {
            shadows.push(end);
            continue;
        }
        let mut offset = end.offset;
        offset.x = lerp_px(start.offset.x, end.offset.x, share);
        offset.y = lerp_px(start.offset.y, end.offset.y, share);
        shadows.push(BoxShadow {
            color: between(start.color, end.color, share),
            offset,
            blur_radius: lerp_px(start.blur_radius, end.blur_radius, share),
            spread_radius: lerp_px(start.spread_radius, end.spread_radius, share),
            inset: end.inset,
        });
    }
    shadows
}

/// Gradients of the same make glide colour by colour; others are swapped, as on the web.
fn lerp_layers(from: &[Layer], to: &[Layer], share: f32) -> Vec<Layer> {
    let mut layers = to.to_vec();
    let is_same_count = from.len() == to.len();
    if !is_same_count {
        return layers;
    }
    for (layer, start) in layers.iter_mut().zip(from) {
        let start = start.stops();
        let stops = layer.stops_mut();
        let is_same_make = start.len() == stops.len();
        if !is_same_make {
            continue;
        }
        for (stop, (color, place)) in stops.iter_mut().zip(start) {
            stop.0 = between(*color, stop.0, share);
            stop.1 = lerp(*place, stop.1, share);
        }
    }
    layers
}

impl Value {
    fn toward(&self, to: &Self, share: f32, rem: Pixels) -> Self {
        match (self, to) {
            (Self::Color(from), Self::Color(to)) => Self::Color(between(*from, *to, share)),
            (Self::Number(from), Self::Number(to)) => Self::Number(lerp(*from, *to, share)),
            (Self::Length(from), Self::Length(to)) => {
                Self::Length(lerp_length(*from, *to, share, rem))
            }
            (Self::Shadows(from), Self::Shadows(to)) => {
                Self::Shadows(lerp_shadows(from, to, share))
            }
            (Self::Clip(from), Self::Clip(to)) => Self::Clip(std::array::from_fn(|side| {
                lerp(from[side], to[side], share)
            })),
            (Self::Layers(from), Self::Layers(to)) => Self::Layers(lerp_layers(from, to, share)),
            _ => to.clone(),
        }
    }
}

impl Glide {
    fn still(prop: Prop, value: Value) -> Self {
        Self {
            prop,
            from: value.clone(),
            to: value,
            start: 0.0,
            pace: Pace::default(),
        }
    }

    fn progress(&self, now: f64) -> f32 {
        let wait = self.start + self.pace.delay as f64;
        let ms = self.pace.ms as f64;
        let has_no_length = ms <= 0.0;
        if has_no_length {
            return if now >= wait { 1.0 } else { 0.0 };
        }
        ((now - wait) / ms).clamp(0.0, 1.0) as f32
    }

    fn value(&self, now: f64, rem: Pixels) -> Value {
        let is_still = self.from == self.to;
        if is_still {
            return self.to.clone();
        }
        let progress = self.progress(now);
        let is_over = progress >= 1.0;
        if is_over {
            return self.to.clone();
        }
        self.from
            .toward(&self.to, self.pace.curve.ease(progress), rem)
    }

    fn is_running(&self, now: f64) -> bool {
        self.from != self.to && self.progress(now) < 1.0
    }

    fn aim(&mut self, to: Value, now: f64, pace: Pace, rem: Pixels) {
        let is_aimed = self.to == to;
        if is_aimed {
            return;
        }
        let glides = pace.moves.has(self.prop.moves());
        if !glides {
            *self = Self::still(self.prop, to);
            return;
        }
        self.from = self.value(now, rem);
        self.to = to;
        self.start = now;
        self.pace = pace;
    }
}

impl Glides {
    /// Sets the look's values to where they are now. Says whether some still travel.
    pub(crate) fn step(
        &mut self,
        look: &mut Look,
        starting: Option<&Look>,
        inherited: Hsla,
        now: f64,
        rem: Pixels,
    ) -> bool {
        let targets = read(look);
        let pace = look.pace();
        if !self.is_known {
            self.is_known = true;
            self.begin(&targets, starting);
        }
        for (prop, target) in &targets {
            let glide = self.all.iter_mut().find(|glide| glide.prop == *prop);
            if let Some(glide) = glide {
                glide.aim(target.clone(), now, pace, rem);
                continue;
            }
            let rest = match prop {
                Prop::Text => Some(Value::Color(inherited)),
                _ => prop.rest(target),
            };
            let mut glide = Glide::still(*prop, rest.unwrap_or_else(|| target.clone()));
            glide.aim(target.clone(), now, pace, rem);
            self.all.push(glide);
        }
        self.leave(&targets, inherited, now, pace, rem);

        let mut is_running = false;
        for glide in &self.all {
            is_running = is_running || glide.is_running(now);
            write(look, glide.prop, glide.value(now, rem));
        }
        is_running
    }

    /// The next draw is the first one again.
    pub(crate) fn forget(&mut self) {
        *self = Self::default();
    }

    /// The first draw: nothing glides, but what `starting` sets starts from there.
    fn begin(&mut self, targets: &Values, starting: Option<&Look>) {
        let first = starting.map(read).unwrap_or_default();
        for (prop, value) in first {
            self.all.push(Glide::still(prop, value));
        }
        for (prop, target) in targets {
            let is_set = self.all.iter().any(|glide| glide.prop == *prop);
            if !is_set {
                self.all.push(Glide::still(*prop, target.clone()));
            }
        }
    }

    /// Values the look does not set any more go back to rest.
    fn leave(&mut self, targets: &Values, inherited: Hsla, now: f64, pace: Pace, rem: Pixels) {
        self.all.retain_mut(|glide| {
            let is_wanted = targets.iter().any(|(prop, _)| *prop == glide.prop);
            if is_wanted {
                return true;
            }
            let rest = match glide.prop {
                Prop::Text => Some(Value::Color(inherited)),
                prop => prop.rest(&glide.to),
            };
            let Some(rest) = rest else {
                return false;
            };
            glide.aim(rest, now, pace, rem);
            glide.is_running(now)
        });
    }
}

fn definite(length: Length) -> Option<DefiniteLength> {
    match length {
        Length::Definite(length) => Some(length),
        Length::Auto => None,
    }
}

fn absolute(length: Length) -> Option<AbsoluteLength> {
    match length {
        Length::Definite(DefiniteLength::Absolute(length)) => Some(length),
        _ => None,
    }
}

fn read(look: &Look) -> Values {
    let style = &*look.style;
    let extra = &*look.extra;
    let mut values = Values::new();
    read_colors(style, extra, &mut values);
    read_numbers(style, extra, &mut values);
    read_lengths(style, extra, &mut values);
    values
}

fn read_colors(style: &StyleRefinement, extra: &Extra, values: &mut Values) {
    let background = style
        .background
        .as_ref()
        .and_then(Fill::color)
        .and_then(|background| background.as_solid());
    let colors = [
        (Prop::Text, style.text.color),
        (Prop::Background, background),
        (Prop::Border, style.border_color),
        (Prop::Fill, extra.fill.flatten()),
        (Prop::Stroke, extra.stroke.flatten()),
        (Prop::RingColor, extra.ring_color),
        (Prop::RingOffsetColor, extra.ring_offset_color),
        (Prop::InsetRingColor, extra.inset_ring_color),
        (Prop::OutlineColor, extra.outline_color),
        (Prop::DecorationColor, extra.decoration_color),
    ];
    for (prop, color) in colors {
        if let Some(color) = color {
            values.push((prop, Value::Color(color)));
        }
    }
    if let Some(layers) = &extra.layers {
        values.push((Prop::Layers, Value::Layers(layers.clone())));
    }
    if let Some(shadows) = &style.box_shadow {
        values.push((Prop::Shadows, Value::Shadows(shadows.clone())));
    }
}

fn read_numbers(style: &StyleRefinement, extra: &Extra, values: &mut Values) {
    let numbers = [
        (Prop::Opacity, style.opacity),
        (Prop::Grow, style.flex_grow),
        (Prop::RingWidth, extra.ring_width.map(f32::from)),
        (Prop::RingOffset, extra.ring_offset_width.map(f32::from)),
        (Prop::InsetRing, extra.inset_ring_width.map(f32::from)),
        (Prop::OutlineWidth, extra.outline_width.map(f32::from)),
        (Prop::ScaleX, extra.scale_x),
        (Prop::ScaleY, extra.scale_y),
        (Prop::Rotate, extra.rotate),
        (Prop::XOffset, extra.x_offset.map(f32::from)),
        (Prop::YOffset, extra.y_offset.map(f32::from)),
        (Prop::Blur, extra.blur),
        (Prop::StrokeWidth, extra.stroke_width),
        (Prop::StrokeOffset, extra.stroke_offset),
    ];
    for (prop, number) in numbers {
        if let Some(number) = number {
            values.push((prop, Value::Number(number)));
        }
    }
}

fn read_lengths(style: &StyleRefinement, extra: &Extra, values: &mut Values) {
    if let Some(clip) = extra.clip {
        values.push((Prop::Clip, Value::Clip(clip)));
    }
    let mut add = |prop: Prop, length: Option<Length>| {
        if let Some(length) = length {
            values.push((prop, Value::Length(length)));
        }
    };
    add(Prop::X, extra.x.map(Into::into));
    add(Prop::Y, extra.y.map(Into::into));
    add(Prop::FontSize, style.text.font_size.map(Into::into));
    for side in BOTH {
        let is_width = side == Side2::Width;
        let pick = |width: Option<Length>, height: Option<Length>| {
            if is_width {
                return width;
            }
            height
        };
        add(Prop::Size(side), pick(style.size.width, style.size.height));
        add(
            Prop::MinSize(side),
            pick(style.min_size.width, style.min_size.height),
        );
        add(
            Prop::MaxSize(side),
            pick(style.max_size.width, style.max_size.height),
        );
        let gap = pick(
            style.gap.width.map(Into::into),
            style.gap.height.map(Into::into),
        );
        add(Prop::Gap(side), gap);
    }
    for (index, side) in ALL.into_iter().enumerate() {
        let inset = &style.inset;
        let insets = [inset.top, inset.right, inset.bottom, inset.left];
        add(Prop::Inset(side), insets[index]);
        let margin = &style.margin;
        let margins = [margin.top, margin.right, margin.bottom, margin.left];
        add(Prop::Margin(side), margins[index]);
        let padding = &style.padding;
        let paddings = [padding.top, padding.right, padding.bottom, padding.left];
        add(Prop::Padding(side), paddings[index].map(Into::into));
        let radii = &style.corner_radii;
        let corners = [
            radii.top_left,
            radii.top_right,
            radii.bottom_right,
            radii.bottom_left,
        ];
        add(Prop::Corner(side), corners[index].map(Into::into));
    }
}

fn write(look: &mut Look, prop: Prop, value: Value) {
    match value {
        Value::Color(color) => write_color(look, prop, color),
        Value::Number(number) => write_number(look, prop, number),
        Value::Length(length) => write_length(look, prop, length),
        Value::Shadows(shadows) => look.style.box_shadow = Some(shadows),
        Value::Clip(clip) => look.extra.clip = Some(clip),
        Value::Layers(layers) => look.extra.layers = Some(layers),
    }
}

fn write_color(look: &mut Look, prop: Prop, color: Hsla) {
    let style = &mut look.style;
    let extra = &mut look.extra;
    match prop {
        Prop::Text => style.text.color = Some(color),
        Prop::Background => {
            let background = style.background.as_ref().and_then(Fill::color);
            let is_gradient = background.is_some_and(|background| background.as_solid().is_none());
            if !is_gradient {
                style.background = Some(color.into());
            }
        }
        Prop::Border => style.border_color = Some(color),
        Prop::Fill => extra.fill = Some(Some(color)),
        Prop::Stroke => extra.stroke = Some(Some(color)),
        Prop::RingColor => extra.ring_color = Some(color),
        Prop::RingOffsetColor => extra.ring_offset_color = Some(color),
        Prop::InsetRingColor => extra.inset_ring_color = Some(color),
        Prop::OutlineColor => extra.outline_color = Some(color),
        Prop::DecorationColor => extra.decoration_color = Some(color),
        _ => {}
    }
}

fn write_number(look: &mut Look, prop: Prop, number: f32) {
    let style = &mut look.style;
    let extra = &mut look.extra;
    match prop {
        Prop::Opacity => style.opacity = Some(number),
        Prop::Grow => style.flex_grow = Some(number),
        Prop::RingWidth => extra.ring_width = Some(px(number)),
        Prop::RingOffset => extra.ring_offset_width = Some(px(number)),
        Prop::InsetRing => extra.inset_ring_width = Some(px(number)),
        Prop::OutlineWidth => extra.outline_width = Some(px(number)),
        Prop::XOffset => extra.x_offset = Some(px(number)),
        Prop::YOffset => extra.y_offset = Some(px(number)),
        Prop::ScaleX => extra.scale_x = Some(number),
        Prop::ScaleY => extra.scale_y = Some(number),
        Prop::Rotate => extra.rotate = Some(number),
        Prop::Blur => extra.blur = Some(number),
        Prop::StrokeWidth => extra.stroke_width = Some(number),
        Prop::StrokeOffset => extra.stroke_offset = Some(number),
        _ => {}
    }
}

fn write_length(look: &mut Look, prop: Prop, length: Length) {
    let style = &mut look.style;
    let extra = &mut look.extra;
    match prop {
        Prop::X => extra.x = definite(length),
        Prop::Y => extra.y = definite(length),
        Prop::FontSize => style.text.font_size = absolute(length),
        Prop::Size(Side2::Width) => style.size.width = Some(length),
        Prop::Size(Side2::Height) => style.size.height = Some(length),
        Prop::MinSize(Side2::Width) => style.min_size.width = Some(length),
        Prop::MinSize(Side2::Height) => style.min_size.height = Some(length),
        Prop::MaxSize(Side2::Width) => style.max_size.width = Some(length),
        Prop::MaxSize(Side2::Height) => style.max_size.height = Some(length),
        Prop::Gap(Side2::Width) => style.gap.width = definite(length),
        Prop::Gap(Side2::Height) => style.gap.height = definite(length),
        Prop::Inset(side) => {
            let inset = &mut style.inset;
            let place = match side {
                Side4::First => &mut inset.top,
                Side4::Second => &mut inset.right,
                Side4::Third => &mut inset.bottom,
                Side4::Fourth => &mut inset.left,
            };
            *place = Some(length);
        }
        Prop::Margin(side) => {
            let margin = &mut style.margin;
            let place = match side {
                Side4::First => &mut margin.top,
                Side4::Second => &mut margin.right,
                Side4::Third => &mut margin.bottom,
                Side4::Fourth => &mut margin.left,
            };
            *place = Some(length);
        }
        Prop::Padding(side) => {
            let padding = &mut style.padding;
            let place = match side {
                Side4::First => &mut padding.top,
                Side4::Second => &mut padding.right,
                Side4::Third => &mut padding.bottom,
                Side4::Fourth => &mut padding.left,
            };
            *place = definite(length);
        }
        Prop::Corner(side) => {
            let radii = &mut style.corner_radii;
            let place = match side {
                Side4::First => &mut radii.top_left,
                Side4::Second => &mut radii.top_right,
                Side4::Third => &mut radii.bottom_right,
                Side4::Fourth => &mut radii.bottom_left,
            };
            *place = absolute(length);
        }
        _ => {}
    }
}

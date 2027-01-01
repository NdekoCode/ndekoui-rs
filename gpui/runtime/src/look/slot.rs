//! The place of a child: it tells the child where it stands, and moves what cannot move itself.

use std::cell::{Cell, RefCell};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;
use std::rc::Rc;

use gpui::{
    AbsoluteLength, AnyElement, App, AvailableSpace, Bounds, Canvas, Corners, Div, Element,
    ElementId, FontStyle, GlobalElementId, HighlightStyle, Hsla, Img, InspectorElementId,
    IntoElement, LayoutId, ParentElement, Pixels, Point, Refineable, SharedString, Size, Stateful,
    StyleRefinement, Styled, StyledText, Svg, TextAlign, Transformation, TransformationMatrix,
    Window, div, point, px, radians, size, svg,
};

use super::Look;
use super::env::{self, Line, Spot};
use super::fitted::Fitted;
use super::typed::TypedText;
use super::wrapping::{Wrapping, balanced_width, start_of_text};
use crate::paint::Layer;
use crate::paint::gradient::color_at;

/// Where a placed element without a `z` is painted: over the plain ones, under `z(1)`.
pub(super) const PLACED: i32 = 1;
const NEAR_LINE: f32 = 1.5;
/// Under this scale a text is a dot: it is not laid out again.
const SMALLEST_SCALE: f32 = 0.02;
/// From the middle of a line of text to its baseline, in shares of the font size.
const BASELINE: f32 = 0.35;

/// The look the elements above give to every icon. It wins over the icon's own look.
pub fn icon_look() -> Look {
    nearest(|frame| frame.svg.clone())
}

/// The look an icon has when it says nothing.
pub fn icon_default() -> Look {
    nearest(|frame| frame.svg_default.clone())
}

fn nearest(pick: impl Fn(&env::Frame) -> Option<Rc<Look>>) -> Look {
    let mut frame = env::frame();
    while let Some(current) = frame {
        if let Some(look) = pick(&current) {
            return (*look).clone();
        }
        frame = current.parent.clone();
    }
    Look::new()
}

/// How the parent writes the text put straight into it.
#[derive(Clone, Default)]
pub(crate) struct Lettering {
    pub tracking: f32,
    pub align: TextAlign,
    pub gradient: Option<Layer>,
    pub is_balanced: bool,
}

pub(crate) struct Place {
    child: RefCell<AnyElement>,
    /// The text, when the child is only that.
    text: Option<SharedString>,
    is_balanced: bool,
    /// The text laid out again at the size of a scale.
    scaled: RefCell<Option<AnyElement>>,
    turned: Cell<Option<Bounds<Pixels>>>,
    bounds: Cell<Bounds<Pixels>>,
    pub spot: Rc<Spot>,
    pub layout: Cell<Option<LayoutId>>,
    pub line: Cell<Option<Line>>,
    /// How far from its place in the layout a row that aligns or balances its texts puts it.
    pub drop: Cell<Point<Pixels>>,
    turn: Cell<isize>,
}

impl Place {
    pub fn paint(&self, window: &mut Window, cx: &mut App) {
        if let (Some(bounds), Some(text)) = (self.turned.get(), &self.text) {
            paint_turned_text(text, bounds, window, cx);
            return;
        }
        let mut scaled = self.scaled.borrow_mut();
        if let Some(scaled) = scaled.as_mut() {
            scaled.paint(window, cx);
            return;
        }
        let mut child = self.child.borrow_mut();
        if let Some(image) = child.downcast_mut::<Img>() {
            self.round_corners(image, window);
        }
        if let Some(fitted) = child.downcast_mut::<Fitted>() {
            self.round_corners(fitted.image(), window);
        }
        let turn = Some(self.turn.get());
        window.with_tab_group(turn, |window| child.paint(window, cx));
    }

    /// An image in a round box that cuts it has the corners of that box.
    fn round_corners(&self, image: &mut Img, window: &Window) {
        let rem = window.rem_size();
        let own = &image.style().corner_radii;
        let corner =
            |radius: Option<AbsoluteLength>| radius.map_or(px(0.0), |radius| radius.to_pixels(rem));
        let corners = Corners {
            top_left: corner(own.top_left),
            top_right: corner(own.top_right),
            bottom_right: corner(own.bottom_right),
            bottom_left: corner(own.bottom_left),
        };
        let bounds = self.bounds.get();
        let round = env::seen_in_round(bounds, corners);
        env::tell_spills(bounds, round);
        let (_, seen) = round;
        let radii = &mut image.style().corner_radii;
        radii.top_left = Some(seen.top_left.into());
        radii.top_right = Some(seen.top_right.into());
        radii.bottom_right = Some(seen.bottom_right.into());
        radii.bottom_left = Some(seen.bottom_left.into());
    }
}

pub(crate) struct Slot(Rc<Place>);

/// The text of a child that is only text.
pub(crate) fn text_of(child: &mut AnyElement) -> Option<SharedString> {
    if let Some(text) = child.downcast_mut::<&'static str>() {
        return Some(SharedString::new_static(text));
    }
    child.downcast_mut::<SharedString>().cloned()
}

impl Slot {
    pub fn new(
        mut child: AnyElement,
        text: Option<SharedString>,
        lettering: &Lettering,
        spot: Spot,
    ) -> (Self, Rc<Place>) {
        if let Some(text) = &text {
            child = wrapped(text, lettering);
        }
        let cell = Rc::new(Place {
            child: RefCell::new(child),
            text,
            is_balanced: lettering.is_balanced,
            scaled: RefCell::new(None),
            turned: Cell::new(None),
            bounds: Cell::default(),
            spot: Rc::new(spot),
            layout: Cell::new(None),
            line: Cell::new(None),
            drop: Cell::default(),
            turn: Cell::new(0),
        });
        (Self(cell.clone()), cell)
    }
}

fn wrapped(text: &SharedString, lettering: &Lettering) -> AnyElement {
    let is_balanced = lettering.is_balanced;
    let lettering = lettering.clone();
    let make = {
        let text = text.clone();
        move || lettered(&text, &lettering)
    };
    Wrapping::new(text.clone(), is_balanced, make).into_any_element()
}

fn lettered(text: &SharedString, lettering: &Lettering) -> AnyElement {
    if lettering.tracking != 0.0 {
        return spaced(text, lettering);
    }
    if let Some(gradient) = &lettering.gradient {
        let highlights = tints(text, gradient, 0.0, 1.0);
        let text = StyledText::new(text.clone()).with_highlights(highlights);
        return text.into_any_element();
    }
    text.clone().into_any_element()
}

/// GPUI has no letter spacing: the letters are set one by one, each word in one piece.
fn spaced(text: &SharedString, lettering: &Lettering) -> AnyElement {
    let gap = lettering.tracking;
    let count = text.chars().count().max(1) as f32;
    let mut position = 0.0;
    let line = div().flex().flex_wrap();
    let mut line = match lettering.align {
        TextAlign::Left => line,
        TextAlign::Center => line.justify_center(),
        TextAlign::Right => line.justify_end(),
    };
    for word in text.split_inclusive(char::is_whitespace) {
        let mut letters = div().flex().flex_none();
        for letter in word.chars() {
            let is_space = letter.is_whitespace();
            let drawn = if is_space { '\u{a0}' } else { letter };
            let mut place = div().flex_none().mr(px(gap));
            if let Some(gradient) = &lettering.gradient {
                let share = position / count;
                place = place.text_color(color_along(gradient, share));
            }
            letters = letters.child(place.child(drawn.to_string()));
            position += 1.0;
        }
        line = line.child(letters);
    }
    line.into_any_element()
}

/// The colour of the letters at one place of the line. A gradient that goes down gives its middle.
fn color_along(gradient: &Layer, share: f32) -> Hsla {
    let Layer::Linear(angle, stops) = gradient else {
        return color_at(gradient.stops(), share);
    };
    let across = angle.to_radians().sin();
    let place = 0.5 + (share - 0.5) * across;
    color_at(stops, place)
}

fn tints(text: &str, gradient: &Layer, from: f32, to: f32) -> Vec<(Range<usize>, HighlightStyle)> {
    let count = text.chars().count().max(1) as f32;
    let letters = text.char_indices().enumerate();
    let tinted = letters.map(|(order, (start, letter))| {
        let middle = (order as f32 + 0.5) / count;
        let share = from + (to - from) * middle;
        let color = color_along(gradient, share);
        let range = start..start + letter.len_utf8();
        (range, HighlightStyle::color(color))
    });
    tinted.collect()
}

impl Slot {
    /// Svg and images written straight in the element take what the element says of them.
    fn dress(&self, window: &Window) {
        let mut child = self.0.child.borrow_mut();
        if let Some(drawing) = child.downcast_mut::<Svg>() {
            let own = drawing.style().clone();
            let mut style = *icon_default().style;
            style.text.color = Some(window.text_style().color);
            style.refine(&own);
            style.refine(&icon_look().style);
            *drawing.style() = style;
        }
    }

    fn is_aware_of_map(&self, child: &mut AnyElement) -> bool {
        let is_boxed = self.0.spot.reads.get() > 0;
        let is_typed = child.downcast_mut::<TypedText>().is_some();
        is_boxed || is_typed || child.downcast_mut::<Canvas<()>>().is_some()
    }

    fn prepaint_moved(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> bool {
        let map = env::map();
        let mut child = self.0.child.borrow_mut();
        if self.is_aware_of_map(&mut child) {
            return child.prepaint(window, cx).is_some();
        }
        let shift = map.apply(bounds.center()) - bounds.center();
        if let Some(drawing) = child.downcast_mut::<Svg>() {
            let turn = map.degrees().to_radians();
            let transformation = Transformation::scale(map.scale())
                .with_translation(shift)
                .with_rotation(radians(turn));
            let plain = std::mem::replace(drawing, svg());
            *drawing = plain.with_transformation(transformation);
            return child.prepaint(window, cx).is_some();
        }
        if let Some(text) = &self.0.text {
            let placed = map.upright(bounds);
            let is_line = is_one_line(bounds.size, window);
            if map.is_turned() && is_line {
                self.0.turned.set(Some(placed));
                return false;
            }
            let scale = map.scale();
            let balanced = if self.0.is_balanced {
                balanced_scaled(text, bounds.size, scale, window, cx)
            } else {
                None
            };
            let scaled = balanced.or_else(|| {
                let (scaled, _) = scaled_text(text, bounds.size, scale, is_line, window, cx)?;
                Some((scaled, px(0.0)))
            });
            if let Some((mut scaled, start)) = scaled {
                let origin = placed.origin + point(start, px(0.0));
                scaled.prepaint_at(origin, window, cx);
                self.0.scaled.replace(Some(scaled));
                return false;
            }
        }
        window.with_element_offset(shift, |window| child.prepaint(window, cx).is_some())
    }
}

fn is_one_line(size: Size<Pixels>, window: &Window) -> bool {
    size.height < window.line_height() * NEAR_LINE
}

/// Past this, the text was already cut at its natural size.
const MOST_SHRUNK: f32 = 0.9;

/// The letters of a small text stand a little further apart: it takes the room it had.
fn fitting_size(text: &SharedString, size: Pixels, room: Pixels, window: &Window) -> Pixels {
    let run = window.text_style().to_run(text.len());
    let texts = window.text_system();
    let line = texts.layout_line(text.clone(), size, &[run], None);
    let share = room / line.width.max(px(1.0));
    let is_near = (MOST_SHRUNK..1.0).contains(&share);
    if is_near { size * share } else { size }
}

/// A balanced text at another size, and where it starts in the room it leaves. None when its lines
/// break elsewhere at that size.
fn balanced_scaled(
    text: &SharedString,
    natural: Size<Pixels>,
    scale: Size<f32>,
    window: &mut Window,
    cx: &mut App,
) -> Option<(AnyElement, Pixels)> {
    let width = balanced_width(text, natural, window)?;
    let room = size(width, natural.height);
    let (scaled, height) = scaled_text(text, room, scale, false, window, cx)?;
    let most_height = natural.height * scale.width.min(scale.height) + px(1.0);
    if height > most_height {
        return None;
    }
    let free = (natural.width - width) * scale.width;
    Some((scaled, start_of_text(free, window)))
}

/// The same text at another size, broken at the same width, and its height.
fn scaled_text(
    text: &SharedString,
    natural: Size<Pixels>,
    scale: Size<f32>,
    is_line: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<(AnyElement, Pixels)> {
    let factor = scale.width.min(scale.height);
    let is_gone = factor < SMALLEST_SCALE;
    if is_gone {
        return None;
    }
    let style = window.text_style();
    let rem = window.rem_size();
    let font_size = style.font_size.to_pixels(rem) * factor;
    let line_height = window.line_height() * factor;
    let width = natural.width * factor + px(1.0);
    let font_size = if is_line {
        fitting_size(text, font_size, natural.width * factor, window)
    } else {
        font_size
    };
    let mut line = div().text_size(font_size).line_height(line_height).w(width);
    if is_line {
        line = line.whitespace_nowrap();
    }
    let mut element = line.child(text.clone()).into_any_element();
    let room = size(
        AvailableSpace::Definite(width),
        AvailableSpace::Definite(natural.height * factor),
    );
    let height = element.layout_as_root(room, window, cx).height;
    Some((element, height))
}

fn escaped(text: &str) -> String {
    let text = text.replace('&', "&amp;");
    text.replace('<', "&lt;")
}

/// GPUI cannot turn its text: a turned line is drawn as svg text, in the nearest system font.
fn paint_turned_text(text: &str, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let map = env::map();
    let style = window.text_style();
    let factor = map.scale().height;
    let font_size = f32::from(style.font_size.to_pixels(window.rem_size())) * factor;
    let width = f32::from(bounds.size.width);
    let height = f32::from(bounds.size.height);
    let is_empty = width < 1.0 || height < 1.0;
    if is_empty {
        return;
    }
    let weight = style.font_weight.0;
    let slant = match style.font_style {
        FontStyle::Normal => "normal",
        FontStyle::Italic | FontStyle::Oblique => "italic",
    };
    let is_named = !style.font_family.starts_with('.');
    let family = if is_named {
        style.font_family.as_ref()
    } else {
        "Helvetica Neue"
    };
    let (start, anchor) = match style.text_align {
        TextAlign::Left => (0.0, "start"),
        TextAlign::Center => (width / 2.0, "middle"),
        TextAlign::Right => (width, "end"),
    };
    let baseline = height / 2.0 + font_size * BASELINE;
    let content = escaped(text);
    let drawing = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}"><text x="{start}" y="{baseline}" text-anchor="{anchor}" font-family="{family}, Helvetica Neue, Helvetica, Arial, sans-serif" font-size="{font_size}" font-weight="{weight}" font-style="{slant}">{content}</text></svg>"#
    );
    let mut hasher = DefaultHasher::new();
    drawing.hash(&mut hasher);
    let hash = hasher.finish();
    let name = SharedString::from(format!("ndekoui-text-{hash:x}"));
    let scale_factor = window.scale_factor();
    let center = bounds.center();
    let turn = map.degrees().to_radians();
    let movement = TransformationMatrix::unit()
        .translate(center.scale(scale_factor))
        .rotate(radians(turn))
        .translate(center.scale(-scale_factor));
    let data = Some(drawing.as_bytes());
    let painted = window.paint_svg(bounds, name, data, movement, style.color, cx);
    debug_assert!(painted.is_ok());
}

impl Slot {
    /// A panel with a `z` in a plain box stands over what comes after that box too: the box is
    /// painted at the level of the panel.
    fn rise_to(&self, level_inside: i32) {
        let spot = &self.0.spot;
        let own = spot.z.get();
        let rises = !spot.keeps_levels.get() && own >= 0;
        if rises {
            spot.z.set(own.max(level_inside));
        }
        let level = spot.z.get();
        if level > PLACED {
            env::tell_level(level);
        }
    }
}

/// How an element of GPUI itself lays its children out: a look below reads it.
fn flow_of_plain(child: &mut AnyElement) -> Option<StyleRefinement> {
    if let Some(child) = child.downcast_mut::<Div>() {
        return Some(child.style().clone());
    }
    let child = child.downcast_mut::<Stateful<Div>>()?;
    Some(child.style().clone())
}

/// The level of an element of GPUI itself. One that nobody knows keeps its turn.
fn level_of_plain(child: &mut AnyElement) -> i32 {
    if child.downcast_mut::<Wrapping>().is_some() {
        return 0;
    }
    let position = if let Some(child) = child.downcast_mut::<Div>() {
        child.style().position
    } else if let Some(child) = child.downcast_mut::<Stateful<Div>>() {
        child.style().position
    } else if let Some(child) = child.downcast_mut::<Svg>() {
        child.style().position
    } else if let Some(child) = child.downcast_mut::<Img>() {
        child.style().position
    } else if let Some(child) = child.downcast_mut::<Fitted>() {
        child.image().style().position
    } else {
        return PLACED;
    };
    position.map_or(0, |_| PLACED)
}

impl Element for Slot {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        self.dress(window);
        let spot = Some(self.0.spot.clone());
        let mut child = self.0.child.borrow_mut();
        let flow = flow_of_plain(&mut child);
        let ((layout_id, line), level_inside) = env::watch_level(|| {
            env::watch_line(|| {
                env::with_spot(spot, || match flow {
                    Some(flow) => env::with_flow(&flow, || child.request_layout(window, cx)),
                    None => child.request_layout(window, cx),
                })
            })
        });
        drop(child);
        self.0.layout.set(Some(layout_id));
        self.0.line.set(line);
        let is_told = self.0.spot.reads.get() > 0;
        if !is_told {
            let mut child = self.0.child.borrow_mut();
            self.0.spot.z.set(level_of_plain(&mut child));
        }
        self.rise_to(level_inside);
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let map = env::map();
        let shift = map.apply(bounds.center()) - bounds.center();
        self.0.bounds.set(bounds + shift);
        self.0.turn.set(env::next_turn());
        let is_still = map.is_same();
        let drop = self.0.drop.get();
        let has_focus = window.with_element_offset(drop, |window| {
            if !is_still {
                return self.prepaint_moved(bounds + drop, window, cx);
            }
            let mut child = self.0.child.borrow_mut();
            child.prepaint(window, cx).is_some()
        });
        if has_focus {
            env::tell_focus();
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        // The parent paints the ones that stand above or below the others.
        let is_flat = self.0.spot.z.get() == 0;
        if is_flat {
            self.0.paint(window, cx);
        }
    }
}

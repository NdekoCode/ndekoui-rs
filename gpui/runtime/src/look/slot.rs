//! The place of a child: it tells the child where it stands, and moves what cannot move itself.

use std::cell::{Cell, RefCell};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;
use std::rc::Rc;

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Canvas, Element, ElementId, FontStyle,
    GlobalElementId, HighlightStyle, Hsla, InspectorElementId, IntoElement, LayoutId,
    ParentElement, Pixels, Refineable, SharedString, Size, Styled, StyledText, Svg, Transformation,
    TransformationMatrix, Window, div, px, radians, size, svg,
};

use super::Look;
use super::env::{self, Spot};
use crate::paint::Layer;
use crate::paint::gradient::color_at;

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
    pub gradient: Option<Layer>,
}

pub(crate) struct Place {
    child: RefCell<AnyElement>,
    /// The text, when the child is only that.
    text: Option<SharedString>,
    /// The text laid out again at the size of a scale.
    scaled: RefCell<Option<AnyElement>>,
    turned: Cell<Option<Bounds<Pixels>>>,
    pub spot: Rc<Spot>,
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
        self.child.borrow_mut().paint(window, cx);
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
            child = lettered(child, text, lettering);
        }
        let cell = Rc::new(Place {
            child: RefCell::new(child),
            text,
            scaled: RefCell::new(None),
            turned: Cell::new(None),
            spot: Rc::new(spot),
        });
        (Self(cell.clone()), cell)
    }
}

fn lettered(child: AnyElement, text: &SharedString, lettering: &Lettering) -> AnyElement {
    if lettering.tracking > 0.0 {
        return spaced(text, lettering);
    }
    if let Some(gradient) = &lettering.gradient {
        let highlights = tints(text, gradient, 0.0, 1.0);
        let text = StyledText::new(text.clone()).with_highlights(highlights);
        return text.into_any_element();
    }
    child
}

/// GPUI has no letter spacing: the letters are set one by one, each word in one piece.
fn spaced(text: &SharedString, lettering: &Lettering) -> AnyElement {
    let gap = lettering.tracking;
    let count = text.chars().count().max(1) as f32;
    let mut position = 0.0;
    let mut line = div().flex().flex_wrap();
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
        is_boxed || child.downcast_mut::<Canvas<()>>().is_some()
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
            let scaled = scaled_text(text, bounds.size, map.scale(), is_line, window, cx);
            if let Some(mut scaled) = scaled {
                scaled.prepaint_at(placed.origin, window, cx);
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

/// The same text at another size, broken at the same width.
fn scaled_text(
    text: &SharedString,
    natural: Size<Pixels>,
    scale: Size<f32>,
    is_line: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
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
    let mut line = div().text_size(font_size).line_height(line_height).w(width);
    if is_line {
        line = line.whitespace_nowrap();
    }
    let mut element = line.child(text.clone()).into_any_element();
    let room = size(
        AvailableSpace::Definite(width),
        AvailableSpace::Definite(natural.height * factor),
    );
    element.layout_as_root(room, window, cx);
    Some(element)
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
    let family = &style.font_family;
    let middle = width / 2.0;
    let baseline = height / 2.0 + font_size * BASELINE;
    let content = escaped(text);
    let drawing = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}"><text x="{middle}" y="{baseline}" text-anchor="middle" font-family="{family}, Helvetica Neue, Helvetica, Arial, sans-serif" font-size="{font_size}" font-weight="{weight}" font-style="{slant}">{content}</text></svg>"#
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
        let layout_id = env::with_spot(spot, || {
            self.0.child.borrow_mut().request_layout(window, cx)
        });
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
        let is_still = env::map().is_same();
        let has_focus = if is_still {
            let mut child = self.0.child.borrow_mut();
            child.prepaint(window, cx).is_some()
        } else {
            self.prepaint_moved(bounds, window, cx)
        };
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

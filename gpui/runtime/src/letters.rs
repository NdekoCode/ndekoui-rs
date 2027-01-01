//! Ordinary text whose letters move. The line is shaped once by GPUI, so kerning and wrapping stay those of
//! the same text at rest; each part (a letter, a word, a line) is then painted with its own move.

use std::ops::Range;

use gpui::{
    App, Bounds, ContentMask, Element, ElementId, FontId, GlobalElementId, GlyphId, Hsla,
    InspectorElementId, LayoutId, Pixels, Point, Radians, ScaledPixels, SharedString, StyledText,
    TextAlign, TextStyle, TransformationMatrix, Window, WrapBoundary, point, px, size,
};
use ndekoui_core::motion::Look;

use crate::css::css_color;

/// The width of one step of a tint, small enough to read as a gradient.
const TINT_STEP: Pixels = px(2.0);

/// Room around a turned letter, as a share of its font size: parts of a glyph leave its cell.
const TURNED_ROOM: f32 = 0.5;

/// Under this share of its size a turned letter is seen from the side.
const FLAT: f32 = 0.01;

/// A letter stretched less than this keeps its own glyph: the eye does not see the difference.
const LEAST_STRETCH: f32 = 0.03;

const TURNED_FAMILY: &str = "Helvetica Neue, Helvetica, Arial, sans-serif";

/// How a part is painted, compared with the same text at rest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LetterMove {
    pub x: f32,
    pub y: f32,
    pub opacity: f32,
    pub color: Option<Hsla>,
    pub scale_x: f32,
    pub scale_y: f32,
    /// Clockwise degrees.
    pub turn: f32,
    /// The point that stays put when the part scales or turns. The middle of the part when absent.
    pub pivot: Option<Point<Pixels>>,
}

impl LetterMove {
    pub const REST: Self = Self {
        x: 0.0,
        y: 0.0,
        opacity: 1.0,
        color: None,
        scale_x: 1.0,
        scale_y: 1.0,
        turn: 0.0,
        pivot: None,
    };

    /// The place and the shape a motion look gives to a letter. Its blur is left out.
    pub fn of(look: &Look) -> Self {
        let scale = look.scale.unwrap_or(1.0);
        let tilt = look.rotate_x.unwrap_or(0.0).to_radians();
        let height = scale * tilt.cos();
        Self {
            x: look.x.unwrap_or(0.0) as f32,
            y: look.y.unwrap_or(0.0) as f32,
            opacity: look.opacity.unwrap_or(1.0) as f32,
            color: look.color.map(css_color),
            scale_x: scale as f32,
            scale_y: height as f32,
            turn: look.rotate.unwrap_or(0.0) as f32,
            ..Self::REST
        }
    }

    /// The move at a share of the way to another one. The colour and the pivot are those of the other one.
    pub fn toward(&self, to: &Self, share: f32) -> Self {
        let mixed = |from: f32, to: f32| from + (to - from) * share;
        Self {
            x: mixed(self.x, to.x),
            y: mixed(self.y, to.y),
            opacity: mixed(self.opacity, to.opacity),
            scale_x: mixed(self.scale_x, to.scale_x),
            scale_y: mixed(self.scale_y, to.scale_y),
            turn: mixed(self.turn, to.turn),
            ..*to
        }
    }
}

/// A part of the text, where it stands at rest, in window pixels.
#[derive(Clone, Copy, Debug)]
pub struct LetterPart {
    pub index: usize,
    pub bounds: Bounds<Pixels>,
    pub text_bounds: Bounds<Pixels>,
    pub font_size: Pixels,
}

type Draw = Box<dyn Fn(LetterPart) -> LetterMove>;
type Tint = Box<dyn Fn(Pixels, Pixels) -> Hsla>;

pub struct Letters {
    text: SharedString,
    parts: Vec<Range<usize>>,
    inner: StyledText,
    draw: Draw,
    tint: Option<Tint>,
    is_clipped: bool,
}

impl Letters {
    /// `parts` are byte ranges in reading order. Letters outside every part stay at rest.
    pub fn new(
        text: impl Into<SharedString>,
        parts: Vec<Range<usize>>,
        draw: impl Fn(LetterPart) -> LetterMove + 'static,
    ) -> Self {
        let text = text.into();
        let inner = StyledText::new(text.clone());
        Self {
            text,
            parts,
            inner,
            draw: Box::new(draw),
            tint: None,
            is_clipped: false,
        }
    }

    /// Colours the letters as a gradient clipped to the text does. The function receives the distance from the
    /// left of the text, then the width of the text.
    pub fn tint(mut self, tint: impl Fn(Pixels, Pixels) -> Hsla + 'static) -> Self {
        self.tint = Some(Box::new(tint));
        self
    }

    /// Shows a part inside its own box at rest only, as `overflow: hidden` around it does.
    pub fn clipped(mut self, is_clipped: bool) -> Self {
        self.is_clipped = is_clipped;
        self
    }

    fn paint_letter(
        &self,
        glyph: &PlacedGlyph,
        moved: &LetterMove,
        text_bounds: Bounds<Pixels>,
        style: &TextStyle,
        window: &mut Window,
        cx: &App,
    ) {
        let pivot = moved.pivot.unwrap_or(glyph.cell().center());
        let is_turned = moved.turn != 0.0;
        let stretch = (moved.scale_x - moved.scale_y).abs();
        let is_stretched = stretch > LEAST_STRETCH;
        let is_drawn_as_picture = is_turned || is_stretched;
        if is_drawn_as_picture {
            let character = self.text[glyph.index..].chars().next();
            let character = character.unwrap_or(' ');
            paint_turned(character, glyph, moved, pivot, style, window, cx);
            return;
        }
        if let Some(tint) = &self.tint {
            paint_tinted(glyph, moved, pivot, text_bounds, tint, window);
            return;
        }
        let color = moved.color.unwrap_or(style.color).opacity(moved.opacity);
        paint_upright(glyph, moved, pivot, color, window);
    }
}

pub fn letter_parts(text: &str) -> Vec<Range<usize>> {
    let mut parts = Vec::new();
    for (start, character) in text.char_indices() {
        let end = start + character.len_utf8();
        parts.push(start..end);
    }
    parts
}

struct PlacedGlyph {
    font_id: FontId,
    id: GlyphId,
    is_emoji: bool,
    index: usize,
    origin: Point<Pixels>,
    width: Pixels,
    baseline: Pixels,
    font_size: Pixels,
    line_height: Pixels,
}

impl PlacedGlyph {
    fn cell(&self) -> Bounds<Pixels> {
        let cell_size = size(self.width, self.line_height);
        Bounds::new(self.origin, cell_size)
    }
}

fn row_start_of(bounds: Bounds<Pixels>, align: TextAlign, row_width: Pixels) -> Pixels {
    let room = bounds.size.width - row_width;
    match align {
        TextAlign::Left => bounds.left(),
        TextAlign::Center => bounds.left() + room / 2.0,
        TextAlign::Right => bounds.left() + room,
    }
}

fn placed_glyphs(text: &StyledText, bounds: Bounds<Pixels>, align: TextAlign) -> Vec<PlacedGlyph> {
    let layout = text.layout();
    let line_height = layout.line_height();
    let mut placed = Vec::new();
    let mut top = bounds.top();
    let mut line_start = 0;
    for line in layout.line_layouts() {
        let line_width = line.unwrapped_layout.width;
        let text_height = line.ascent() + line.descent();
        let baseline = (line_height - text_height) / 2.0 + line.ascent();
        let mut row_starts = vec![px(0.0)];
        for boundary in line.wrap_boundaries() {
            let glyph = &line.runs()[boundary.run_ix].glyphs[boundary.glyph_ix];
            row_starts.push(glyph.position.x);
        }
        let mut row = 0;
        let mut positions = Vec::new();
        for (run_ix, run) in line.runs().iter().enumerate() {
            for (glyph_ix, glyph) in run.glyphs.iter().enumerate() {
                let here = WrapBoundary { run_ix, glyph_ix };
                let next_boundary = line.wrap_boundaries().get(row);
                let starts_row = next_boundary == Some(&here);
                if starts_row {
                    row += 1;
                }
                positions.push((run.font_id, glyph, row));
            }
        }
        for (place, (font_id, glyph, row)) in positions.iter().enumerate() {
            let row_from = row_starts[*row];
            let row_end = row_starts.get(row + 1).copied().unwrap_or(line_width);
            let next = positions.get(place + 1).filter(|next| next.2 == *row);
            let glyph_end = next.map_or(row_end, |next| next.1.position.x);
            let row_left = row_start_of(bounds, align, row_end - row_from);
            let left = row_left + glyph.position.x - row_from;
            let row_top = top + line_height * *row as f32;
            placed.push(PlacedGlyph {
                font_id: *font_id,
                id: glyph.id,
                is_emoji: glyph.is_emoji,
                index: line_start + glyph.index,
                origin: point(left, row_top),
                width: glyph_end - glyph.position.x,
                baseline,
                font_size: line.font_size(),
                line_height,
            });
        }
        top += line.size(line_height).height;
        line_start += line.len() + 1;
    }
    placed
}

fn part_of(parts: &[Range<usize>], index: usize) -> Option<usize> {
    let after = parts.partition_point(|part| part.start <= index);
    let place = after.checked_sub(1)?;
    let is_inside = parts[place].contains(&index);
    is_inside.then_some(place)
}

fn boxes_of(parts: &[Range<usize>], glyphs: &[PlacedGlyph]) -> Vec<Option<Bounds<Pixels>>> {
    let mut boxes: Vec<Option<Bounds<Pixels>>> = vec![None; parts.len()];
    for glyph in glyphs {
        let Some(place) = part_of(parts, glyph.index) else {
            continue;
        };
        let cell = glyph.cell();
        let known = boxes[place];
        let joined = known.map_or(cell, |known| known.union(&cell));
        boxes[place] = Some(joined);
    }
    boxes
}

fn escaped(character: char) -> String {
    match character {
        '<' => "&lt;".to_string(),
        '>' => "&gt;".to_string(),
        '&' => "&amp;".to_string(),
        other => other.to_string(),
    }
}

fn drawing_of(character: char, glyph: &PlacedGlyph, room: f32, weight: f32) -> String {
    let width = f32::from(glyph.width) + room * 2.0;
    let height = f32::from(glyph.line_height) + room * 2.0;
    let baseline = f32::from(glyph.baseline) + room;
    let font_size = f32::from(glyph.font_size);
    let letter = escaped(character);
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\"><text x=\"{room}\" y=\"{baseline}\" font-family=\"{TURNED_FAMILY}\" font-size=\"{font_size}\" font-weight=\"{weight}\">{letter}</text></svg>"
    )
}

fn matrix_of(moved: &LetterMove, pivot: Point<Pixels>, scale_factor: f32) -> TransformationMatrix {
    let anchor = pivot.scale(scale_factor);
    let back = point(ScaledPixels(-anchor.x.0), ScaledPixels(-anchor.y.0));
    let across = ScaledPixels(moved.x * scale_factor);
    let down = ScaledPixels(moved.y * scale_factor);
    let place = point(anchor.x + across, anchor.y + down);
    TransformationMatrix::unit()
        .translate(place)
        .rotate(Radians(moved.turn.to_radians()))
        .scale(size(moved.scale_x, moved.scale_y))
        .translate(back)
}

fn paint_turned(
    character: char,
    glyph: &PlacedGlyph,
    moved: &LetterMove,
    pivot: Point<Pixels>,
    style: &TextStyle,
    window: &mut Window,
    cx: &App,
) {
    let is_blank = character.is_whitespace();
    let is_flat = moved.scale_x.abs() < FLAT || moved.scale_y.abs() < FLAT;
    if is_blank || is_flat {
        return;
    }
    let room = f32::from(glyph.font_size) * TURNED_ROOM;
    let weight = style.font_weight.0;
    let drawing = drawing_of(character, glyph, room, weight);
    let name = format!("letter:{character}:{}:{weight}", glyph.font_size);
    let bounds = glyph.cell().dilate(px(room));
    let matrix = matrix_of(moved, pivot, window.scale_factor());
    let color = moved.color.unwrap_or(style.color).opacity(moved.opacity);
    let _ = window.paint_svg(
        bounds,
        SharedString::from(name),
        Some(drawing.as_bytes()),
        matrix,
        color,
        cx,
    );
}

fn paint_upright(
    glyph: &PlacedGlyph,
    moved: &LetterMove,
    pivot: Point<Pixels>,
    color: Hsla,
    window: &mut Window,
) {
    let scale = moved.scale_x;
    let from_pivot = glyph.origin - pivot;
    let scaled = point(from_pivot.x * scale, from_pivot.y * scale);
    let offset = point(px(moved.x), px(moved.y + f32::from(glyph.baseline) * scale));
    let origin = pivot + scaled + offset;
    let font_size = glyph.font_size * scale;
    let is_gone = font_size < px(1.0);
    if is_gone {
        return;
    }
    let _ = if glyph.is_emoji {
        window.paint_emoji(origin, glyph.font_id, glyph.id, font_size)
    } else {
        window.paint_glyph(origin, glyph.font_id, glyph.id, font_size, color)
    };
}

fn paint_tinted(
    glyph: &PlacedGlyph,
    moved: &LetterMove,
    pivot: Point<Pixels>,
    text_bounds: Bounds<Pixels>,
    tint: &Tint,
    window: &mut Window,
) {
    let cell = glyph.cell();
    let mut left = cell.left() - TINT_STEP;
    let end = cell.right() + TINT_STEP;
    while left < end {
        let middle = left + TINT_STEP / 2.0;
        let distance = middle - text_bounds.left();
        let color = tint(distance, text_bounds.size.width).opacity(moved.opacity);
        let origin = point(left, cell.top() - cell.size.height);
        let strip = size(TINT_STEP, cell.size.height * 3.0);
        let mask = ContentMask {
            bounds: Bounds::new(origin, strip),
        };
        window.with_content_mask(Some(mask), |window| {
            paint_upright(glyph, moved, pivot, color, window);
        });
        left += TINT_STEP;
    }
}

impl Element for Letters {
    type RequestLayoutState = TextStyle;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, TextStyle) {
        let style = window.text_style();
        let (layout_id, ()) = self.inner.request_layout(id, inspector_id, window, cx);
        (layout_id, style)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut TextStyle,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner
            .prepaint(id, inspector_id, bounds, &mut (), window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        style: &mut TextStyle,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let glyphs = placed_glyphs(&self.inner, bounds, style.text_align);
        let boxes = boxes_of(&self.parts, &glyphs);
        let font_size = style.font_size.to_pixels(window.rem_size());
        let mut moves = Vec::new();
        for (index, part_box) in boxes.iter().enumerate() {
            let moved = part_box.map(|part_box| {
                (self.draw)(LetterPart {
                    index,
                    bounds: part_box,
                    text_bounds: bounds,
                    font_size,
                })
            });
            moves.push(moved);
        }
        for glyph in &glyphs {
            let place = part_of(&self.parts, glyph.index);
            let part_box = place.and_then(|place| boxes[place]);
            let moved = place.and_then(|place| moves[place]);
            let mut moved = moved.unwrap_or(LetterMove::REST);
            let is_hidden = moved.opacity <= 0.0;
            if is_hidden {
                continue;
            }
            let middle = part_box.unwrap_or(glyph.cell()).center();
            moved.pivot.get_or_insert(middle);
            let clip = part_box.filter(|_| self.is_clipped);
            let mask = clip.map(|bounds| ContentMask { bounds });
            window.with_content_mask(mask, |window| {
                self.paint_letter(glyph, &moved, bounds, style, window, cx);
            });
        }
    }
}

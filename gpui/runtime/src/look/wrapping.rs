//! A text whose narrowest width is its longest word. GPUI answers its whole length, so a text
//! in a row or in a grid would push its parent wider instead of breaking its line.

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Display, Element, ElementId, GlobalElementId,
    GridTemplate, GridTemplateMinSize, InspectorElementId, IntoElement, JustifyContent, LayoutId,
    ParentElement, Pixels, Point, SharedString, Size, Style, Styled, StyledText, TextAlign,
    WhiteSpace, Window, WrapBoundary, div, point, px, size,
};

use super::env;

/// Browsers stop balancing over this many lines.
const MOST_BALANCED_LINES: usize = 6;
const PRECISION: Pixels = px(1.0);

pub(super) struct Wrapping {
    child: AnyElement,
    text: SharedString,
    /// Makes the text again, when its lines break elsewhere.
    again: Option<Box<dyn Fn() -> AnyElement>>,
    is_balanced: bool,
}

/// A `StyledText` that breaks its lines where a plain text does. It has to say its text again.
pub fn breaking(text: impl Into<SharedString>, styled: StyledText) -> impl IntoElement {
    Wrapping {
        child: styled.into_any_element(),
        text: text.into(),
        again: None,
        is_balanced: false,
    }
}

impl Wrapping {
    pub fn new(
        text: SharedString,
        is_balanced: bool,
        make: impl Fn() -> AnyElement + 'static,
    ) -> Self {
        let child = make();
        let make: Box<dyn Fn() -> AnyElement> = Box::new(make);
        Self {
            child,
            text,
            again: Some(make),
            is_balanced,
        }
    }

    /// The same text in a narrower box, with as many lines and about the same length on each.
    fn balance(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> bool {
        let Some(make) = self.again.as_ref().filter(|_| self.is_balanced) else {
            return false;
        };
        if !self.breaks(window) {
            return false;
        }
        let Some(width) = balanced_width(&self.text, bounds.size, window) else {
            return false;
        };
        let count = line_count(bounds.size, window);
        // GPUI cuts a clamped text by its length alone: in the narrow box it would lose its end.
        let spare_lines = count + 1;
        let mut narrow = div().w(width);
        // Not `line_clamp(..)`, which also cuts the foot of the letters under a tight line.
        narrow.text_style().line_clamp = Some(spare_lines);
        let mut child = narrow.child(make()).into_any_element();
        let room = size(width.into(), AvailableSpace::MaxContent);
        let height = child.layout_as_root(room, window, cx).height;
        let is_taller = height > bounds.size.height + PRECISION;
        if is_taller {
            return false;
        }
        let free = bounds.size.width - width;
        let start = start_of_text(free, window);
        child.prepaint_at(bounds.origin + point(start, px(0.0)), window, cx);
        self.child = child;
        true
    }

    /// GPUI counts the space at the end of a line in its length, and browsers do not: a word that
    /// fits went to the next line, or a line started with a space. Breaks the same lines again in a
    /// box one space wider, when the text stays as tall.
    fn hang_spaces(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> bool {
        let Some(make) = &self.again else {
            return false;
        };
        let style = window.text_style();
        let is_one_line = bounds.size.height < window.line_height() * 1.5;
        if is_one_line || !self.breaks(window) {
            return false;
        }
        let room = bounds.size.width;
        let space = space_width(window);
        let width = room + space;
        let (now, _) = breaks_at(&self.text, room, window);
        let (next, last_width) = breaks_at(&self.text, width, window);
        let is_same = now == next;
        // The last line has no space at its end to hang.
        let spills = last_width > room;
        let most_lines = style.line_clamp.unwrap_or(usize::MAX);
        let is_cut = now.len() >= most_lines;
        if is_same || spills || is_cut || now.len() != next.len() {
            return false;
        }
        let mut child = div().w(width).child(make()).into_any_element();
        let place = size(width.into(), AvailableSpace::MaxContent);
        let height = child.layout_as_root(place, window, cx).height;
        let is_as_tall = (height - bounds.size.height).abs() <= PRECISION;
        if !is_as_tall {
            return false;
        }
        let before = match style.text_align {
            TextAlign::Left => px(0.0),
            TextAlign::Center => space / 2.0,
            TextAlign::Right => space,
        };
        child.prepaint_at(bounds.origin - point(before, px(0.0)), window, cx);
        self.child = child;
        true
    }

    fn breaks(&self, window: &Window) -> bool {
        let has_words = self.text.trim().contains(char::is_whitespace);
        has_words && window.text_style().white_space == WhiteSpace::Normal
    }
}

/// One line of boxes: the first one, the one after the last, and their length.
#[derive(Clone, Copy)]
struct Row {
    start: usize,
    end: usize,
    width: Pixels,
}

fn rows_at(boxes: &[Bounds<Pixels>], width: Pixels) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    for (index, item) in boxes.iter().enumerate() {
        let item_width = item.size.width;
        let last = rows.last_mut();
        let fitting = last.filter(|row| row.width + item_width <= width);
        match fitting {
            Some(row) => {
                row.end = index + 1;
                row.width += item_width;
            }
            None => rows.push(Row {
                start: index,
                end: index + 1,
                width: item_width,
            }),
        }
    }
    rows
}

/// The lines the layout made: a box that does not stand after the one before starts another.
fn rows_of_layout(boxes: &[Bounds<Pixels>]) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    for (index, item) in boxes.iter().enumerate() {
        let is_after = index > 0 && item.left() > boxes[index - 1].left();
        match rows.last_mut().filter(|_| is_after) {
            Some(row) => {
                row.end = index + 1;
                row.width += item.size.width;
            }
            None => rows.push(Row {
                start: index,
                end: index + 1,
                width: item.size.width,
            }),
        }
    }
    rows
}

/// How far each box goes for lines of about the same length. `share` is where a line stands in the
/// room it leaves: 0 at the start, 0.5 in the middle, 1 at the end.
pub(super) fn balanced(boxes: &[Bounds<Pixels>], share: f32) -> Vec<Point<Pixels>> {
    let still = vec![Point::default(); boxes.len()];
    let rows = rows_of_layout(boxes);
    let count = rows.len();
    let has_lines = (2..=MOST_BALANCED_LINES).contains(&count);
    if !has_lines {
        return still;
    }
    let widest = rows.iter().fold(px(0.0), |most, row| most.max(row.width));
    let mut short = boxes
        .iter()
        .fold(px(0.0), |most, item| most.max(item.size.width));
    let mut wide = widest + PRECISION;
    while wide - short > PRECISION {
        let middle = (short + wide) / 2.0;
        let fits = rows_at(boxes, middle).len() <= count;
        if fits {
            wide = middle;
        } else {
            short = middle;
        }
    }
    let next = rows_at(boxes, wide);
    if next.len() != count {
        return still;
    }
    // A line stands around the middle of its tallest box.
    let middle_of = |row: &Row| {
        let tallest = boxes[row.start..row.end].iter().max_by(|one, other| {
            one.size
                .height
                .as_f32()
                .total_cmp(&other.size.height.as_f32())
        });
        tallest.map_or(px(0.0), |item| item.center().y)
    };
    let anchor = boxes[0].left() + rows[0].width * share;
    let mut moves = still;
    for (line, row) in next.iter().enumerate() {
        let new_middle = middle_of(&rows[line]);
        let mut left = anchor - row.width * share;
        for index in row.start..row.end {
            let old_row = rows
                .iter()
                .find(|old| (old.start..old.end).contains(&index));
            let old_middle = old_row.map_or(new_middle, middle_of);
            let down = new_middle - old_middle;
            moves[index] = point(left - boxes[index].left(), down);
            left += boxes[index].size.width;
        }
    }
    moves
}

fn lines_at(text: &SharedString, width: Pixels, window: &Window) -> usize {
    let style = window.text_style();
    let font_size = style.font_size.to_pixels(window.rem_size());
    let runs = [style.to_run(text.len())];
    let texts = window.text_system();
    let lines = texts.shape_text(text.clone(), font_size, &runs, Some(width), None);
    let lines = lines.unwrap_or_default();
    lines
        .iter()
        .map(|line| line.wrap_boundaries().len() + 1)
        .sum()
}

fn space_width(window: &Window) -> Pixels {
    let style = window.text_style();
    let font_size = style.font_size.to_pixels(window.rem_size());
    let runs = [style.to_run(1)];
    let texts = window.text_system();
    texts.layout_line(" ", font_size, &runs, None).width
}

/// Where the lines of the text break, and the length of the last one.
fn breaks_at(text: &SharedString, width: Pixels, window: &Window) -> (Vec<WrapBoundary>, Pixels) {
    let style = window.text_style();
    let font_size = style.font_size.to_pixels(window.rem_size());
    let runs = [style.to_run(text.len())];
    let texts = window.text_system();
    let lines = texts.shape_text(text.clone(), font_size, &runs, Some(width), None);
    let lines = lines.unwrap_or_default();
    let mut breaks = Vec::new();
    let mut last_width = px(0.0);
    for line in &lines {
        breaks.extend_from_slice(line.wrap_boundaries());
        last_width = line.unwrapped_layout.width;
        if let Some(last) = line.wrap_boundaries().last() {
            let glyphs = &line.runs()[last.run_ix].glyphs;
            last_width -= glyphs[last.glyph_ix].position.x;
        }
    }
    (breaks, last_width)
}

fn line_count(room: Size<Pixels>, window: &Window) -> usize {
    let count = room.height / window.line_height();
    count.round() as usize
}

/// The width that gives a text lines of about the same length, when it has several and is not cut.
pub(super) fn balanced_width(
    text: &SharedString,
    room: Size<Pixels>,
    window: &Window,
) -> Option<Pixels> {
    let count = line_count(room, window);
    let has_lines = (2..=MOST_BALANCED_LINES).contains(&count);
    if !has_lines {
        return None;
    }
    let is_cut = lines_at(text, room.width, window) > count;
    if is_cut {
        return None;
    }
    Some(narrowest(text, count, room.width, window))
}

/// Where a narrower text starts in the room it leaves free.
pub(super) fn start_of_text(free: Pixels, window: &Window) -> Pixels {
    match window.text_style().text_align {
        TextAlign::Left => px(0.0),
        TextAlign::Center => free / 2.0,
        TextAlign::Right => free,
    }
}

/// The smallest width that keeps the text on `count` lines.
fn narrowest(text: &SharedString, count: usize, widest: Pixels, window: &Window) -> Pixels {
    let mut short = longest_word_width(text, window);
    let mut wide = widest;
    while wide - short > PRECISION {
        let middle = (short + wide) / 2.0;
        let fits = lines_at(text, middle, window) <= count;
        if fits {
            wide = middle;
        } else {
            short = middle;
        }
    }
    wide.ceil().min(widest)
}

fn longest_word_width(text: &str, window: &Window) -> Pixels {
    let words = text.split_whitespace();
    let longest = words.max_by_key(|word| word.chars().count());
    let word = longest.unwrap_or_default().to_string();
    let style = window.text_style();
    let font_size = style.font_size.to_pixels(window.rem_size());
    let runs = [style.to_run(word.len())];
    let line = window
        .text_system()
        .layout_line(word, font_size, &runs, None);
    line.width.ceil()
}

/// From the top of a line of text to the line its letters stand on.
fn baseline(window: &Window) -> Pixels {
    let style = window.text_style();
    let rem = window.rem_size();
    let font_size = style.font_size.to_pixels(rem);
    let texts = window.text_system();
    let font = texts.resolve_font(&style.font());
    let ascent = texts.ascent(font, font_size);
    // The fonts of macOS count it under zero, so GPUI's own `baseline_offset` is too low.
    let descent = texts.descent(font, font_size).abs();
    let above = (window.line_height() - ascent - descent) / 2.0;
    above + ascent
}

/// One column that goes from nothing to the whole text, never narrower than the longest word.
fn column(text: &str, window: &Window) -> Style {
    let align = window.text_style().text_align;
    let mut style = Style {
        display: Display::Grid,
        ..Style::default()
    };
    style.grid_cols = Some(GridTemplate {
        repeat: 1,
        min_size: GridTemplateMinSize::MaxContent,
    });
    style.min_size.width = longest_word_width(text, window).into();
    style.justify_content = Some(match align {
        TextAlign::Left => JustifyContent::Start,
        TextAlign::Center => JustifyContent::Center,
        TextAlign::Right => JustifyContent::End,
    });
    style
}

impl Element for Wrapping {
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
        let text = self.child.request_layout(window, cx);
        env::tell_line((text, baseline(window)));
        if !self.breaks(window) {
            return (text, ());
        }
        let column = column(&self.text, window);
        (window.request_layout(column, [text], cx), ())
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
        let is_balanced = self.balance(bounds, window, cx);
        let is_settled = is_balanced || self.hang_spaces(bounds, window, cx);
        if is_settled {
            return;
        }
        self.child.prepaint(window, cx);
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
        self.child.paint(window, cx);
    }
}

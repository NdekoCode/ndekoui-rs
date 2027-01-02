//! A few words of a sentence with a drawing of their own, which can break over several lines.

use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, HighlightStyle,
    InspectorElementId, IntoElement, LayoutId, Pixels, Point, SharedString, StyledText, TextAlign,
    TextLayout, Window, point, px, size,
};

use super::Look;
use super::flow::highlight_of;
use crate::motion::Mover;

type Draw = Rc<dyn Fn(&TextLayout, Range<usize>, &mut Window)>;

#[derive(Clone)]
pub struct WordMark {
    text: SharedString,
    highlight: HighlightStyle,
    under: Option<Draw>,
    over: Option<Draw>,
    mover: Option<Rc<dyn Mover>>,
    moved: Rc<Cell<Point<Pixels>>>,
}

impl WordMark {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            highlight: HighlightStyle::default(),
            under: None,
            over: None,
            mover: None,
            moved: Rc::default(),
        }
    }

    /// Only the colour and the weight of the words count: the sentence keeps the rest.
    pub fn look(mut self, look: &Look) -> Self {
        self.highlight = highlight_of(look).unwrap_or_default();
        self
    }

    pub fn under(
        mut self,
        draw: impl Fn(&TextLayout, Range<usize>, &mut Window) + 'static,
    ) -> Self {
        self.under = Some(Rc::new(draw));
        self
    }

    pub fn over(mut self, draw: impl Fn(&TextLayout, Range<usize>, &mut Window) + 'static) -> Self {
        self.over = Some(Rc::new(draw));
        self
    }

    /// How far the mover asks to draw from the words, for `under` and `over`.
    pub fn moved(&self) -> Rc<Cell<Point<Pixels>>> {
        self.moved.clone()
    }

    /// The words tell it where they stand. They never move: only their drawings can.
    pub fn told(mut self, mover: impl Mover) -> Self {
        self.mover = Some(Rc::new(mover));
        self
    }

    pub(super) fn text(&self) -> &str {
        &self.text
    }

    pub(super) fn highlight(&self) -> HighlightStyle {
        self.highlight
    }
}

/// The box of the letters of each row of a stretch, as tall as the font and not as the line.
pub fn rows_of(layout: &TextLayout, range: Range<usize>, align: TextAlign) -> Vec<Bounds<Pixels>> {
    let bounds = layout.bounds();
    let line_height = layout.line_height();
    let text = layout.text();
    let mut rows = Vec::new();
    let mut top = bounds.top();
    let mut line_start = 0;
    for line in layout.line_layouts() {
        let height = line.ascent() + line.descent();
        let mut ends = Vec::new();
        for boundary in line.wrap_boundaries() {
            let glyph = &line.runs()[boundary.run_ix].glyphs[boundary.glyph_ix];
            ends.push(glyph.index);
        }
        ends.push(line.len());
        let place_of = |index: usize| line.unwrapped_layout.x_for_index(index);
        let kept_end = |start: usize, end: usize| {
            let row_text = &text[line_start + start..line_start + end];
            start + row_text.trim_end().len()
        };
        let first = range.start.saturating_sub(line_start);
        let last = range.end.saturating_sub(line_start);
        let mut row_start = 0;
        for row_end in ends {
            let row_left = place_of(row_start);
            let row_width = place_of(kept_end(row_start, row_end)) - row_left;
            let room = bounds.size.width - row_width;
            let indent = match align {
                TextAlign::Left => px(0.0),
                TextAlign::Center => room / 2.0,
                TextAlign::Right => room,
            };
            let start = first.max(row_start);
            let end = last.min(row_end);
            if start < end {
                let left = place_of(start) - row_left;
                let right = place_of(kept_end(start, end)) - row_left;
                let down = (line_height - height) / 2.0;
                let origin = point(bounds.left() + indent + left, top + down);
                let width = right - left;
                if width >= px(1.0) {
                    rows.push(Bounds::new(origin, size(width, height)));
                }
            }
            top += line_height;
            row_start = row_end;
        }
        line_start += line.len() + 1;
    }
    rows
}

/// A text with the drawings of its marks.
pub(super) struct Marked {
    child: AnyElement,
    layout: TextLayout,
    marks: Vec<(Range<usize>, WordMark)>,
}

impl Marked {
    pub fn new(
        text: SharedString,
        highlights: Vec<(Range<usize>, HighlightStyle)>,
        marks: Vec<(Range<usize>, WordMark)>,
    ) -> Self {
        let text = StyledText::new(text).with_highlights(highlights);
        Self {
            layout: text.layout().clone(),
            child: text.into_any_element(),
            marks,
        }
    }

    fn tell(&self, window: &mut Window, cx: &mut App) {
        let align = window.text_style().text_align;
        for (range, mark) in &self.marks {
            let Some(mover) = &mark.mover else {
                continue;
            };
            let rows = rows_of(&self.layout, range.clone(), align);
            let whole = rows.into_iter().reduce(|whole, row| whole.union(&row));
            if let Some(whole) = whole {
                mark.moved.set(mover.placed(whole, window, cx));
            }
        }
    }
}

impl Element for Marked {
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
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
        self.tell(window, cx);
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
        for (range, mark) in &self.marks {
            if let Some(under) = &mark.under {
                under(&self.layout, range.clone(), window);
            }
        }
        self.child.paint(window, cx);
        for (range, mark) in &self.marks {
            if let Some(over) = &mark.over {
                over(&self.layout, range.clone(), window);
            }
        }
    }
}

/// Alone, or beside something that is no text, it is a text like another.
impl Element for WordMark {
    type RequestLayoutState = AnyElement;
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
    ) -> (LayoutId, AnyElement) {
        let range = 0..self.text.len();
        let highlights = vec![(range.clone(), self.highlight)];
        let marks = vec![(range, self.clone())];
        let marked = Marked::new(self.text.clone(), highlights, marks);
        let mut child = marked.into_any_element();
        (child.request_layout(window, cx), child)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        child: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        child: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        child.paint(window, cx);
    }
}

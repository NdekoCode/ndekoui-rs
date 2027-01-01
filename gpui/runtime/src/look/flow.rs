//! Text beside elements in one block: on the web they follow one another as words do.

use std::ops::Range;

use gpui::{
    AlignContent, AlignItems, AnyElement, Canvas, DefiniteLength, Display, Fill, FlexDirection,
    FlexWrap, FontFeatures, HighlightStyle, IntoElement, JustifyContent, ParentElement, Position,
    Refineable, SharedString, StyleRefinement, Styled, TextAlign, TextStyle, TextStyleRefinement,
    WhiteSpace, Window, div, px,
};

use super::Look;
use super::boxed::Boxed;
use super::draw::color_lines;
use super::mark::{Marked, WordMark};
use super::slot::text_of;
use super::weight::weight_of_words;
use super::wrapping::Wrapping;

/// Lays the children of a plain block out as a sentence, when text stands beside something else.
pub(super) fn sentence(
    look: &mut Look,
    children: Vec<AnyElement>,
    window: &Window,
) -> Vec<AnyElement> {
    let is_block = matches!(look.style.display, None | Some(Display::Block));
    let is_spaced = look.style.gap.width.is_some();
    let is_inline = look.extra.is_inline.unwrap_or(false) && !is_spaced;
    if !is_block && !is_inline {
        return children;
    }
    let mut children = children;
    let mut count = 0;
    let mut has_text = false;
    let mut has_block = false;
    for child in &mut children {
        if is_apart(child) {
            continue;
        }
        count += 1;
        let is_text = text_of(child).is_some();
        let is_word_box = is_inline && is_wording(child);
        has_text = has_text || is_text || is_word_box;
        has_block = has_block || is_block_box(child);
    }
    // A button keeps its text in the middle of its height.
    let is_button = look.extra.hugs.unwrap_or(false);
    let is_one_text = has_text && count == 1;
    if is_one_text && !is_button {
        // In a row the text would keep its whole length: a block cuts it or breaks its lines.
        look.style.display = Some(Display::Block);
    }
    let is_sentence = has_text && !has_block && count > 1;
    if !is_sentence {
        return children;
    }
    // A button lays out its icons itself: only its words become one text.
    if is_button && !children.iter_mut().all(is_wording) {
        return children;
    }
    let mut parts = Vec::new();
    let mut apart = Vec::new();
    for mut child in children {
        if is_apart(&mut child) {
            apart.push(child);
        } else {
            parts.push(child);
        }
    }
    let mut parts = match as_one_text(look, &mut parts, window) {
        Some(text) => {
            if !is_button {
                look.style.display = Some(Display::Block);
            }
            vec![text]
        }
        None => as_words(look, parts, window),
    };
    parts.extend(apart);
    parts
}

/// Text, or a box that is only words written another way.
fn is_wording(child: &mut AnyElement) -> bool {
    if is_apart(child) || text_of(child).is_some() {
        return true;
    }
    let inside = child.downcast_mut::<Boxed>();
    let Some((parts, _)) = inside.and_then(Boxed::wording) else {
        return false;
    };
    parts.iter_mut().all(is_wording)
}

/// Whether text stands beside something else among these children.
pub(crate) fn has_words(children: &mut [AnyElement]) -> bool {
    let is_several = children.len() > 1;
    is_several && children.iter_mut().any(|child| text_of(child).is_some())
}

fn is_apart(child: &mut AnyElement) -> bool {
    if let Some(watcher) = child.downcast_mut::<Canvas<()>>() {
        return watcher.style().position == Some(Position::Absolute);
    }
    let Some(child) = child.downcast_mut::<Boxed>() else {
        return false;
    };
    child.written_look().style.position == Some(Position::Absolute)
}

/// A box that takes the whole line on the web too.
fn is_block_box(child: &mut AnyElement) -> bool {
    let Some(child) = child.downcast_mut::<Boxed>() else {
        return false;
    };
    let style = &child.written_look().style;
    let is_column = matches!(
        style.flex_direction,
        Some(FlexDirection::Column | FlexDirection::ColumnReverse)
    );
    let is_grid = style.display == Some(Display::Grid);
    let is_wide = style.size.width == Some(gpui::relative(1.0).into());
    is_column || is_grid || is_wide
}

/// A padding so small that the coloured word does without it.
fn is_thin(length: Option<DefiniteLength>) -> bool {
    let Some(length) = length else {
        return true;
    };
    let DefiniteLength::Absolute(length) = length else {
        return false;
    };
    length.to_pixels(px(16.0)) <= px(2.0)
}

/// What one run of text can carry of a look, or nothing when the look asks for more.
pub(super) fn highlight_of(look: &Look) -> Option<HighlightStyle> {
    let mut look = look.clone();
    color_lines(&mut look);
    let is_inline = look.extra.is_inline.unwrap_or(false);
    let is_spaced = look.style.gap.width.is_some();
    if is_inline && !is_spaced {
        // Words inside words: the row is only there for what is not text.
        look.extra.is_inline = None;
        look.style.display = None;
        look.style.flex_wrap = None;
        look.style.align_items = None;
    }
    look.extra.decoration_color = None;
    look.extra.moves = None;
    look.extra.ms = None;
    look.extra.curve = None;
    let has_more = !look.rules.is_empty() || look.extra.is_set() || look.parts.is_some();
    if has_more {
        return None;
    }
    let mut style = *look.style;
    let text = std::mem::take(&mut style.text);
    let mut background = text.background_color;
    let painted = style.background.as_ref().and_then(Fill::color);
    if let Some(color) = painted.and_then(|color| color.as_solid()) {
        background = Some(color);
        style.background = None;
        style.corner_radii = Default::default();
        if is_thin(style.padding.left) && is_thin(style.padding.right) {
            style.padding.left = None;
            style.padding.right = None;
        }
    }
    let opacity = style.opacity.take();
    let highlight = HighlightStyle {
        color: text.color,
        font_weight: text.font_weight,
        font_style: text.font_style,
        background_color: background,
        underline: text.underline,
        strikethrough: text.strikethrough,
        fade_out: opacity.map(|opacity| 1.0 - opacity),
    };
    let rest = TextStyleRefinement {
        color: None,
        font_weight: None,
        font_style: None,
        background_color: None,
        underline: None,
        strikethrough: None,
        white_space: None,
        font_features: None,
        ..text
    };
    let is_only_text = style == StyleRefinement::default();
    let has_plain_text = rest == TextStyleRefinement::default();
    (is_only_text && has_plain_text).then_some(highlight)
}

/// The same text with spaces and hyphens where a line does not break.
fn unbroken(text: &str) -> String {
    let text = text.replace(' ', "\u{a0}");
    text.replace('-', "\u{2011}")
}

/// The words of a sentence, with the looks that some of them have.
#[derive(Default)]
struct Wording {
    whole: String,
    highlights: Vec<(Range<usize>, HighlightStyle)>,
    marks: Vec<(Range<usize>, WordMark)>,
    features: Option<FontFeatures>,
}

impl Wording {
    fn push(&mut self, text: &str, highlight: HighlightStyle) {
        let start = self.whole.len();
        self.whole.push_str(text);
        let is_plain = highlight == HighlightStyle::default();
        let is_nothing = text.is_empty();
        if !is_plain && !is_nothing {
            self.highlights.push((start..self.whole.len(), highlight));
        }
    }

    /// Nothing when a part is more than words. `around` is the look of the words it stands in.
    fn add(
        &mut self,
        part: &mut AnyElement,
        around: HighlightStyle,
        is_unbroken: bool,
    ) -> Option<()> {
        if let Some(text) = text_of(part) {
            if is_unbroken {
                self.push(&unbroken(&text), around);
            } else {
                self.push(&text, around);
            }
            return Some(());
        }
        if let Some(mark) = part.downcast_mut::<WordMark>() {
            let start = self.whole.len();
            self.push(mark.text(), around.highlight(mark.highlight()));
            self.marks.push((start..self.whole.len(), mark.clone()));
            return Some(());
        }
        let part = part.downcast_mut::<Boxed>()?;
        let text = &part.written_look().style.text;
        let features = text.font_features.clone();
        let is_unbroken = is_unbroken || text.white_space == Some(WhiteSpace::Nowrap);
        let (parts, own) = part.wording()?;
        // Figures of one width are asked of the whole sentence: a highlight cannot.
        self.features = features.or(self.features.take());
        let mut highlight = around.highlight(own);
        if own.color.is_some() {
            // GPUI mixes a translucent colour with the one around: the nearest one wins alone.
            highlight.color = own.color;
        }
        for part in parts {
            self.add(part, highlight, is_unbroken)?;
        }
        Some(())
    }
}

/// A translucent colour written as an opaque one that fades, which GPUI does not mix.
fn with_faded_color(highlight: HighlightStyle) -> HighlightStyle {
    let Some(color) = highlight.color else {
        return highlight;
    };
    if color.a >= 1.0 {
        return highlight;
    }
    let shown = 1.0 - highlight.fade_out.unwrap_or(0.0);
    HighlightStyle {
        color: Some(color.alpha(1.0)),
        fade_out: Some(1.0 - shown * color.a),
        ..highlight
    }
}

/// One text with its bold or coloured words, which breaks its lines anywhere.
fn as_one_text(look: &mut Look, parts: &mut [AnyElement], window: &Window) -> Option<AnyElement> {
    let is_lettered = look.extra.tracking.is_some() || look.extra.has_gradient_text.is_some();
    if is_lettered {
        return None;
    }
    let mut wording = Wording::default();
    for part in parts {
        wording.add(part, HighlightStyle::default(), false)?;
    }
    let Wording {
        whole,
        mut highlights,
        marks,
        features,
    } = wording;
    if features.is_some() {
        look.style.text.font_features = features;
    }
    for (_, highlight) in &mut highlights {
        let weight = highlight.font_weight;
        highlight.font_weight =
            weight.map(|weight| weight_of_words(weight, &look.style.text, window));
        *highlight = with_faded_color(*highlight);
    }
    let whole = SharedString::from(whole);
    let is_balanced = look.extra.is_balanced.unwrap_or(false);
    let make = {
        let whole = whole.clone();
        move || {
            let text = Marked::new(whole.clone(), highlights.clone(), marks.clone());
            text.into_any_element()
        }
    };
    Some(Wrapping::new(whole, is_balanced, make).into_any_element())
}

/// A row that wraps, with each word on its own.
fn as_words(look: &mut Look, parts: Vec<AnyElement>, window: &Window) -> Vec<AnyElement> {
    let around = window.text_style();
    let text = &look.style.text;
    let align = text.text_align.unwrap_or(around.text_align);
    let white_space = text.white_space.unwrap_or(around.white_space);
    look.extra.is_sentence = Some(true);
    let mut line = around.clone();
    line.refine(text);
    let style = &mut look.style;
    style.display = Some(Display::Flex);
    style.align_items.get_or_insert(AlignItems::Center);
    style.justify_content.get_or_insert(match align {
        TextAlign::Left => JustifyContent::FlexStart,
        TextAlign::Center => JustifyContent::Center,
        TextAlign::Right => JustifyContent::FlexEnd,
    });
    let can_wrap = white_space == WhiteSpace::Normal;
    if !can_wrap {
        style.flex_wrap = Some(FlexWrap::NoWrap);
        return parts;
    }
    style.flex_wrap = Some(FlexWrap::Wrap);
    // The lines of a text never share the height that is left.
    style.align_content.get_or_insert(AlignContent::FlexStart);
    let mut words: Vec<AnyElement> = Vec::new();
    let mut is_after_box = false;
    for mut part in parts {
        let Some(text) = text_of(&mut part) else {
            if let Some(part) = part.downcast_mut::<Boxed>() {
                hug_letters(part.written_look_mut(), &line, window);
            }
            words.push(part);
            is_after_box = true;
            continue;
        };
        for word in text.split_inclusive(char::is_whitespace) {
            let is_glued = is_after_box;
            is_after_box = false;
            let word = SharedString::from(word.to_string()).into_any_element();
            let before = if is_glued { words.pop() } else { None };
            words.push(match before {
                Some(before) => glued(before, word),
                None => word,
            });
        }
    }
    words
}

/// The background of inline words is as tall as their letters: the margins keep the line.
fn hug_letters(look: &mut Look, line: &TextStyle, window: &Window) {
    if !look.extra.hugs_letters.unwrap_or(false) {
        return;
    }
    let rem = window.rem_size();
    let size = line.font_size.to_pixels(rem);
    let whole = line.line_height.to_pixels(size.into(), rem);
    let mut own = line.clone();
    own.refine(&look.style.text);
    let own_size = own.font_size.to_pixels(rem);
    let fonts = window.text_system();
    let font = fonts.resolve_font(&own.font());
    let letters = fonts.ascent(font, own_size) + fonts.descent(font, own_size).abs();
    let padding = &look.style.padding;
    let room = |side: Option<DefiniteLength>| {
        side.map_or(px(0.0), |side| side.to_pixels(size.into(), rem))
    };
    let beside = (whole - letters) / 2.0;
    let above = beside - room(padding.top);
    let under = beside - room(padding.bottom);
    look.style.text.line_height = Some(letters.into());
    look.style.margin.top = Some(above.into());
    look.style.margin.bottom = Some(under.into());
}

/// A comma or a space never starts a line: it stays with the box before it.
fn glued(before: AnyElement, word: AnyElement) -> AnyElement {
    let pair = div().flex().items_center();
    pair.child(before).child(word).into_any_element()
}

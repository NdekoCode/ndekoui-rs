//! The scroll area of Base UI 1.9.0, without a DOM: when its scrollbars
//! show, the size and place of their thumbs, the corner between them, the
//! edges its content overflows, the styles its parts write, and where a
//! thumb drag, a press on a track or a wheel turn on a scrollbar scrolls the
//! viewport, as `ScrollAreaViewport`'s `computeThumbPosition` and the
//! scrollbar's and the root's handlers decide.
//!
//! Each flavour's `scroll_area` part measures its elements, hands the
//! numbers to these rules and writes their answers back.

use crate::Orientation;
use crate::js::js_number;

/// How long a scrollbar keeps `data-scrolling` after the last scroll, in
/// milliseconds: `SCROLL_TIMEOUT`.
pub const SCROLL_TIMEOUT_MS: u64 = 500;

/// How long without a scroll event ends a scroll, in milliseconds. Until
/// then a scroll the user started still counts as the user's.
pub const SCROLL_END_MS: u64 = 100;

/// The smallest a thumb gets, in pixels: `MIN_THUMB_SIZE`.
pub const MIN_THUMB_SIZE: f64 = 16.0;

/// How close to an edge, in pixels, a scroll position reads as that edge.
const SCROLL_EDGE_TOLERANCE_PX: f64 = 1.0;

/// What Base UI's ids start with, ahead of React's own id.
pub const ID_PREFIX: &str = "base-ui-";

/// The class that hides the viewport's own scrollbars.
pub const DISABLE_SCROLLBAR_CLASS: &str = "base-ui-disable-scrollbar";

/// The stylesheet that class needs, which Base UI renders before each root.
pub const DISABLE_SCROLLBAR_STYLE: &str = ".base-ui-disable-scrollbar{scrollbar-width:none}.base-ui-disable-scrollbar::-webkit-scrollbar{display:none}";

/// The `data-precedence` React writes on that stylesheet.
pub const DISABLE_SCROLLBAR_PRECEDENCE: &str = "base-ui:low";

/// The viewport's own style.
pub const VIEWPORT_STYLE: &str = "overflow:scroll";

/// The vertical scrollbar's custom property for its thumb's height.
pub const THUMB_HEIGHT_VAR: &str = "--scroll-area-thumb-height";

/// The horizontal scrollbar's custom property for its thumb's width.
pub const THUMB_WIDTH_VAR: &str = "--scroll-area-thumb-width";

/// The viewport's custom properties for how far its content overflows
/// each edge, in the order of [`ThumbLayout::overflow`].
pub const OVERFLOW_VARS: [&str; 4] = [
    "--scroll-area-overflow-x-start",
    "--scroll-area-overflow-x-end",
    "--scroll-area-overflow-y-start",
    "--scroll-area-overflow-y-end",
];

/// The `scroll-snap-type` a drag sets on the viewport, since a snapping
/// viewport makes the thumb jump between snap points.
pub const SNAP_NONE: &str = "none";

const VERTICAL: &str = "vertical";

/// A width and a height, in pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    /// The width.
    pub width: f64,
    /// The height.
    pub height: f64,
}

/// Which scrollbars and corner have nothing to show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HiddenState {
    /// The content fits across the viewport.
    pub x: bool,
    /// The content fits down the viewport.
    pub y: bool,
    /// At least one scrollbar is hidden, so the corner is too.
    pub corner: bool,
}

impl Default for HiddenState {
    /// Everything hidden, as before the first measurement.
    fn default() -> Self {
        Self {
            x: true,
            y: true,
            corner: true,
        }
    }
}

impl HiddenState {
    /// Whether the scrollbar of `orientation` is hidden.
    pub fn hides(self, orientation: Orientation) -> bool {
        match orientation {
            Orientation::Horizontal => self.x,
            Orientation::Vertical => self.y,
        }
    }

    /// The viewport's `tabindex`: in the tab order only while it scrolls,
    /// so a keyboard can scroll it.
    pub fn viewport_tab_index(self) -> i32 {
        let fits = self.x && self.y;
        if fits {
            return -1;
        }
        0
    }
}

/// The edges past which content hides, beyond their thresholds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OverflowEdges {
    /// Content hides past the inline start.
    pub x_start: bool,
    /// Content hides past the inline end.
    pub x_end: bool,
    /// Content hides above.
    pub y_start: bool,
    /// Content hides below.
    pub y_end: bool,
}

/// How far, in pixels, content must hide past each edge before that edge
/// counts as overflowed: `overflowEdgeThreshold`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EdgeThresholds {
    /// The inline start.
    pub x_start: f64,
    /// The inline end.
    pub x_end: f64,
    /// The top.
    pub y_start: f64,
    /// The bottom.
    pub y_end: f64,
}

impl EdgeThresholds {
    /// The same threshold at every edge.
    pub fn uniform(threshold: f64) -> Self {
        Self {
            x_start: threshold,
            x_end: threshold,
            y_start: threshold,
            y_end: threshold,
        }
    }

    /// The thresholds Base UI uses: none below 0, and 0 for a value that is
    /// not a number.
    pub fn normalized(self) -> Self {
        Self {
            x_start: at_least_zero(self.x_start),
            x_end: at_least_zero(self.x_end),
            y_start: at_least_zero(self.y_start),
            y_end: at_least_zero(self.y_end),
        }
    }
}

fn at_least_zero(value: f64) -> f64 {
    if value.is_nan() {
        return 0.0;
    }
    value.max(0.0)
}

/// What the viewport measures.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewportMetrics {
    /// `scrollWidth`.
    pub scroll_width: f64,
    /// `scrollHeight`.
    pub scroll_height: f64,
    /// `clientWidth`.
    pub client_width: f64,
    /// `clientHeight`.
    pub client_height: f64,
    /// `scrollLeft`.
    pub scroll_left: f64,
    /// `scrollTop`.
    pub scroll_top: f64,
}

impl ViewportMetrics {
    /// Whether `other` has the same box and content sizes, whatever the
    /// scroll position. A first resize report with the same sizes as the
    /// mount's measurement changes nothing.
    pub fn same_sizes(&self, other: &Self) -> bool {
        let same_height = self.client_height == other.client_height;
        let same_content_height = self.scroll_height == other.scroll_height;
        let same_width = self.client_width == other.client_width;
        let same_content_width = self.scroll_width == other.scroll_width;
        let same_down = same_height && same_content_height;
        let same_across = same_width && same_content_width;
        same_down && same_across
    }
}

/// What a scrollbar measures along and across its axis.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BarMetrics {
    /// Its length along its axis: `offsetHeight` down, `offsetWidth`
    /// across.
    pub length: f64,
    /// Its thickness: `offsetWidth` down, `offsetHeight` across. It sizes
    /// the corner.
    pub thickness: f64,
    /// Its padding at both ends of its axis.
    pub padding: f64,
    /// Its thumb's margins along the axis, or `None` without a thumb.
    pub thumb_margin: Option<f64>,
}

/// What a layout pass reads.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LayoutInput {
    /// The viewport.
    pub viewport: ViewportMetrics,
    /// The horizontal scrollbar, when it is drawn.
    pub bar_x: Option<BarMetrics>,
    /// The vertical scrollbar, when it is drawn.
    pub bar_y: Option<BarMetrics>,
    /// The corner's size as last set. The scrollbars leave room for the
    /// corner only until it has a size, since the layout then makes room.
    pub corner_size: Size,
    /// The overflow thresholds, normalized.
    pub thresholds: EdgeThresholds,
    /// Whether the page reads right to left.
    pub rtl: bool,
}

/// Where a thumb sits along its scrollbar.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThumbPlace {
    /// Its offset from the start of the track, in pixels.
    pub offset: f64,
    /// Its shrunk size while the content bounces past an edge, which
    /// overrides the scrollbar's size property on the thumb.
    pub overscroll_size: Option<f64>,
}

impl ThumbPlace {
    /// The thumb's `transform`.
    pub fn transform(self, orientation: Orientation) -> String {
        let offset = js_number(self.offset);
        match orientation {
            Orientation::Vertical => format!("translate3d(0,{offset}px,0)"),
            Orientation::Horizontal => format!("translate3d({offset}px,0,0)"),
        }
    }

    /// The value of the thumb's own size property: empty to remove it.
    pub fn size_value(self) -> String {
        let Some(size) = self.overscroll_size else {
            return String::new();
        };
        pixels(size)
    }
}

/// What a layout pass decides.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThumbLayout {
    /// The scrollbars and corner with nothing to show.
    pub hidden: HiddenState,
    /// The thumbs' size: the width of the horizontal one, the height of
    /// the vertical one.
    pub thumb_size: Size,
    /// The horizontal thumb's place, when it is drawn.
    pub thumb_x: Option<ThumbPlace>,
    /// The vertical thumb's place, when it is drawn.
    pub thumb_y: Option<ThumbPlace>,
    /// How far the content hides past the inline start and end, the top
    /// and the bottom, in pixels.
    pub overflow: [f64; 4],
    /// The corner's size. A part without a corner element keeps the size
    /// it had.
    pub corner_size: Size,
    /// The edges the content overflows.
    pub edges: OverflowEdges,
}

impl ThumbLayout {
    /// The viewport's overflow properties and their values.
    pub fn overflow_values(&self) -> [(&'static str, String); 4] {
        let mut values: [(&'static str, String); 4] = Default::default();
        for (index, name) in OVERFLOW_VARS.iter().enumerate() {
            let value = pixels(self.overflow[index]);
            values[index] = (name, value);
        }
        values
    }
}

/// `value` in pixels, as JavaScript prints it in a style.
pub fn pixels(value: f64) -> String {
    let number = js_number(value);
    format!("{number}px")
}

/// A length as React writes a number in a style: pixels, but a bare 0.
fn react_length(value: f64) -> String {
    let is_zero = value == 0.0;
    if is_zero {
        return "0".to_string();
    }
    pixels(value)
}

/// Which scrollbars have nothing to show: the content fits the viewport
/// along their axis.
pub fn hidden_state(viewport: &ViewportMetrics) -> HiddenState {
    let y = viewport.client_height >= viewport.scroll_height;
    let x = viewport.client_width >= viewport.scroll_width;
    let corner = y || x;
    HiddenState { x, y, corner }
}

/// A scroll position measured from the start, snapped to an edge within a
/// pixel of it: `normalizeScrollOffset`.
pub fn normalize_scroll_offset(value: f64, max: f64) -> f64 {
    if max <= 0.0 {
        return 0.0;
    }
    let clamped = clamp(value, 0.0, max);
    let start_distance = clamped;
    let end_distance = max - clamped;
    let near_start = start_distance <= SCROLL_EDGE_TOLERANCE_PX;
    let near_end = end_distance <= SCROLL_EDGE_TOLERANCE_PX;
    let near_both = near_start && near_end;
    if near_both {
        let start_is_closer = start_distance <= end_distance;
        if start_is_closer {
            return 0.0;
        }
        return max;
    }
    if near_start {
        return 0.0;
    }
    if near_end {
        return max;
    }
    clamped
}

/// The layout of the scrollbars for what `input` measures, or `None` while
/// the viewport has no content to measure.
pub fn thumb_layout(input: &LayoutInput) -> Option<ThumbLayout> {
    let viewport = input.viewport;
    let has_no_height = viewport.scroll_height == 0.0;
    let has_no_width = viewport.scroll_width == 0.0;
    let is_empty = has_no_height || has_no_width;
    if is_empty {
        return None;
    }
    let hidden = hidden_state(&viewport);
    let ratio_x = viewport.client_width / viewport.scroll_width;
    let ratio_y = viewport.client_height / viewport.scroll_height;
    let max_scroll_left = max_scroll(viewport.scroll_width, viewport.client_width);
    let max_scroll_top = max_scroll(viewport.scroll_height, viewport.client_height);
    let scroll_left_from_start = left_from_start(input, hidden, max_scroll_left);
    let (left_start, left_end) = distances(hidden.x, scroll_left_from_start, max_scroll_left);
    let scroll_top_from_start = normalize_scroll_offset(viewport.scroll_top, max_scroll_top);
    let (top_start, top_end) = distances(hidden.y, scroll_top_from_start, max_scroll_top);
    let corner_size = corner_size_of(input, hidden);
    let thumb_size = thumb_size_of(input, hidden, corner_size, ratio_x, ratio_y);
    let thumb_y = vertical_thumb(input, thumb_size.height, max_scroll_top);
    let thumb_x = horizontal_thumb(input, thumb_size.width, max_scroll_left);
    let overflow = [left_start, left_end, top_start, top_end];
    let thresholds = input.thresholds;
    let edges = OverflowEdges {
        x_start: !hidden.x && left_start > thresholds.x_start,
        x_end: !hidden.x && left_end > thresholds.x_end,
        y_start: !hidden.y && top_start > thresholds.y_start,
        y_end: !hidden.y && top_end > thresholds.y_end,
    };
    let layout = ThumbLayout {
        hidden,
        thumb_size,
        thumb_x,
        thumb_y,
        overflow,
        corner_size,
        edges,
    };
    Some(layout)
}

fn max_scroll(scroll_size: f64, client_size: f64) -> f64 {
    let range = scroll_size - client_size;
    range.max(0.0)
}

/// How far the content is scrolled from its inline start, which a right
/// to left page counts down from 0.
fn left_from_start(input: &LayoutInput, hidden: HiddenState, max_scroll_left: f64) -> f64 {
    if hidden.x {
        return 0.0;
    }
    let scroll_left = input.viewport.scroll_left;
    let from_start = start_relative(scroll_left, input.rtl);
    normalize_scroll_offset(from_start, max_scroll_left)
}

fn start_relative(scroll_left: f64, rtl: bool) -> f64 {
    if rtl {
        return -scroll_left;
    }
    scroll_left
}

/// The distances from the start and to the end, both 0 when the
/// scrollbar is hidden.
fn distances(is_hidden: bool, from_start: f64, max: f64) -> (f64, f64) {
    if is_hidden {
        return (0.0, 0.0);
    }
    let from_end = max - from_start;
    (from_start, from_end)
}

/// The corner fills the space between two drawn scrollbars.
fn corner_size_of(input: &LayoutInput, hidden: HiddenState) -> Size {
    let has_both = !hidden.x && !hidden.y;
    if !has_both {
        return Size::default();
    }
    let width = thickness_of(input.bar_y);
    let height = thickness_of(input.bar_x);
    Size { width, height }
}

fn thickness_of(bar: Option<BarMetrics>) -> f64 {
    let Some(bar) = bar else {
        return 0.0;
    };
    bar.thickness
}

fn padding_of(bar: Option<BarMetrics>) -> f64 {
    let Some(bar) = bar else {
        return 0.0;
    };
    bar.padding
}

fn thumb_margin_of(bar: Option<BarMetrics>) -> f64 {
    let margin = bar.and_then(|bar| bar.thumb_margin);
    margin.unwrap_or(0.0)
}

/// The thumbs' size: the visible share of the content, at least
/// [`MIN_THUMB_SIZE`].
fn thumb_size_of(
    input: &LayoutInput,
    hidden: HiddenState,
    corner: Size,
    ratio_x: f64,
    ratio_y: f64,
) -> Size {
    let viewport = input.viewport;
    let corner_unsized = input.corner_size == Size::default();
    let corner_room = room_for_corner(corner_unsized, corner);
    let next_width = shown_length(hidden.x, viewport.client_width);
    let next_height = shown_length(hidden.y, viewport.client_height);
    let ideal_width = next_width - padding_of(input.bar_x) - thumb_margin_of(input.bar_x);
    let ideal_height = next_height - padding_of(input.bar_y) - thumb_margin_of(input.bar_y);
    let max_width = track_room(input.bar_x, corner_room.width, ideal_width);
    let max_height = track_room(input.bar_y, corner_room.height, ideal_height);
    let width = js_max(MIN_THUMB_SIZE, max_width * ratio_x);
    let height = js_max(MIN_THUMB_SIZE, max_height * ratio_y);
    Size { width, height }
}

/// The room the scrollbars leave for a corner not sized yet.
fn room_for_corner(corner_unsized: bool, corner: Size) -> Size {
    if corner_unsized {
        return corner;
    }
    Size::default()
}

fn shown_length(is_hidden: bool, client_length: f64) -> f64 {
    if is_hidden {
        return 0.0;
    }
    client_length
}

/// The longest a thumb can be: the track less the corner's room, at most
/// the ideal length.
fn track_room(bar: Option<BarMetrics>, corner_room: f64, ideal: f64) -> f64 {
    let Some(bar) = bar else {
        return ideal;
    };
    let track = bar.length - corner_room;
    js_min(track, ideal)
}

fn vertical_thumb(
    input: &LayoutInput,
    thumb_height: f64,
    max_scroll_top: f64,
) -> Option<ThumbPlace> {
    let bar = input.bar_y?;
    let margin = bar.thumb_margin?;
    let max_offset = bar.length - thumb_height - bar.padding - margin;
    let viewport = input.viewport;
    let track = ThumbTrack {
        max_scroll: max_scroll_top,
        content: viewport.scroll_height,
        size: thumb_height,
        max_offset,
    };
    let place = overscroll_thumb(viewport.scroll_top, track);
    Some(place)
}

fn horizontal_thumb(
    input: &LayoutInput,
    thumb_width: f64,
    max_scroll_left: f64,
) -> Option<ThumbPlace> {
    let bar = input.bar_x?;
    let margin = bar.thumb_margin?;
    let max_offset = bar.length - thumb_width - bar.padding - margin;
    let viewport = input.viewport;
    let track = ThumbTrack {
        max_scroll: max_scroll_left,
        content: viewport.scroll_width,
        size: thumb_width,
        max_offset,
    };
    let from_start = start_relative(viewport.scroll_left, input.rtl);
    let place = overscroll_thumb(from_start, track);
    let offset = start_relative(place.offset, input.rtl);
    let placed = ThumbPlace { offset, ..place };
    Some(placed)
}

/// What a thumb moves along.
#[derive(Clone, Copy)]
struct ThumbTrack {
    max_scroll: f64,
    content: f64,
    size: f64,
    max_offset: f64,
}

/// The thumb's offset for a scroll position measured from the start. Past
/// an edge, as Safari's bounce scrolls, the thumb shrinks against that
/// edge by `content / (content + overscroll)`: `applyOverscrollThumb`.
fn overscroll_thumb(from_start: f64, track: ThumbTrack) -> ThumbPlace {
    let clamped = clamp(from_start, 0.0, track.max_scroll);
    let overscroll = from_start - clamped;
    let stretched = track.content + overscroll.abs();
    let shrunk = track.size * track.content / stretched;
    let next_size = js_max(MIN_THUMB_SIZE, shrunk);
    let has_overscroll = is_truthy(overscroll);
    let overscroll_size = has_overscroll.then_some(next_size);
    let offset = offset_along(clamped, track);
    let past_end = overscroll > 0.0;
    let push = push_past_end(past_end, track.size, next_size);
    ThumbPlace {
        offset: offset + push,
        overscroll_size,
    }
}

/// Whether JavaScript reads `value` as true: neither 0 nor `NaN`.
fn is_truthy(value: f64) -> bool {
    let is_zero = value == 0.0;
    let is_nan = value.is_nan();
    !is_zero && !is_nan
}

fn offset_along(clamped: f64, track: ThumbTrack) -> f64 {
    let has_range = is_truthy(track.max_scroll);
    if !has_range {
        return 0.0;
    }
    clamped / track.max_scroll * track.max_offset
}

fn push_past_end(past_end: bool, size: f64, next_size: f64) -> f64 {
    if past_end {
        return size - next_size;
    }
    0.0
}

/// The root's style: placed for its scrollbars, with the corner's size for
/// them to stop short of.
pub fn root_style(corner: Size) -> String {
    let height = pixels(corner.height);
    let width = pixels(corner.width);
    format!(
        "position:relative;--scroll-area-corner-height:{height};--scroll-area-corner-width:{width}"
    )
}

/// A scrollbar's style: laid over the viewport's edge, hidden until the
/// first measurement unless `is_measured`, with its thumb's size.
pub fn scrollbar_style(orientation: Orientation, thumb_size: Size, is_measured: bool) -> String {
    let base = "position:absolute;touch-action:none;-webkit-user-select:none;user-select:none";
    let visibility = hidden_until_measured(is_measured);
    match orientation {
        Orientation::Vertical => {
            let height = pixels(thumb_size.height);
            format!(
                "{base};{visibility}top:0;bottom:var(--scroll-area-corner-height);inset-inline-end:0;{THUMB_HEIGHT_VAR}:{height}"
            )
        }
        Orientation::Horizontal => {
            let width = pixels(thumb_size.width);
            format!(
                "{base};{visibility}inset-inline-start:0;inset-inline-end:var(--scroll-area-corner-width);bottom:0;{THUMB_WIDTH_VAR}:{width}"
            )
        }
    }
}

fn hidden_until_measured(is_measured: bool) -> &'static str {
    if is_measured {
        return "";
    }
    "visibility:hidden;"
}

/// The thumb's `visibility`: hidden until the first measurement.
pub fn thumb_visibility(is_measured: bool) -> Option<&'static str> {
    if is_measured {
        return None;
    }
    Some("hidden")
}

/// The property that sizes a thumb along its scrollbar, and its value.
pub fn thumb_size_property(orientation: Orientation) -> (&'static str, &'static str) {
    match orientation {
        Orientation::Vertical => ("height", "var(--scroll-area-thumb-height)"),
        Orientation::Horizontal => ("width", "var(--scroll-area-thumb-width)"),
    }
}

/// The custom property a thumb shrinks through past an edge.
pub fn thumb_size_var(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Vertical => THUMB_HEIGHT_VAR,
        Orientation::Horizontal => THUMB_WIDTH_VAR,
    }
}

/// The corner's style: in the bottom inline-end corner, at its size.
pub fn corner_style(size: Size) -> String {
    let width = react_length(size.width);
    let height = react_length(size.height);
    format!("position:absolute;bottom:0;inset-inline-end:0;width:{width};height:{height}")
}

/// The orientation a `data-orientation` value names: vertical, or
/// horizontal for anything else, as the root's drag reads it.
pub fn orientation_named(value: Option<&str>) -> Orientation {
    let is_vertical = value == Some(VERTICAL);
    if is_vertical {
        return Orientation::Vertical;
    }
    Orientation::Horizontal
}

/// The spacing a measure reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spacing {
    /// A scrollbar's padding.
    Padding,
    /// A thumb's margins.
    Margin,
}

/// The spacing at both ends of an axis, from its start and end as
/// computed styles print them: `getOffset`. Across, a thumb's margins
/// count the start twice, since Safari misreports the end in right to left
/// pages. Not a number when a side does not read as one.
pub fn axis_offset(start: &str, end: &str, spacing: Spacing, orientation: Orientation) -> f64 {
    let start = parse_float(start);
    let is_across = orientation == Orientation::Horizontal;
    let is_margin = spacing == Spacing::Margin;
    let doubles_start = is_across && is_margin;
    if doubles_start {
        return start * 2.0;
    }
    let end = parse_float(end);
    start + end
}

/// The number at the start of `text`, as JavaScript's `parseFloat` reads
/// it, or not a number.
pub fn parse_float(text: &str) -> f64 {
    let trimmed = text.trim_start();
    let length = number_prefix_length(trimmed);
    let prefix = &trimmed[..length];
    let parsed = prefix.parse::<f64>();
    parsed.unwrap_or(f64::NAN)
}

/// The length of the longest decimal number `text` starts with: a sign,
/// digits with at most one point, and an exponent.
fn number_prefix_length(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut index = 0;
    let has_sign = matches!(bytes.first(), Some(b'+' | b'-'));
    if has_sign {
        index += 1;
    }
    let integer_end = digits_end(bytes, index);
    let mut end = integer_end;
    let mut has_digits = integer_end > index;
    let has_point = bytes.get(end) == Some(&b'.');
    if has_point {
        let fraction_start = end + 1;
        let fraction_end = digits_end(bytes, fraction_start);
        let has_fraction = fraction_end > fraction_start;
        has_digits = has_digits || has_fraction;
        end = fraction_end;
    }
    if !has_digits {
        return 0;
    }
    end + exponent_length(bytes, end)
}

fn digits_end(bytes: &[u8], start: usize) -> usize {
    let mut end = start;
    while bytes.get(end).is_some_and(u8::is_ascii_digit) {
        end += 1;
    }
    end
}

/// The length of an exponent at `start`, or 0 when none is complete.
fn exponent_length(bytes: &[u8], start: usize) -> usize {
    let has_marker = matches!(bytes.get(start), Some(b'e' | b'E'));
    if !has_marker {
        return 0;
    }
    let mut digits_start = start + 1;
    let has_sign = matches!(bytes.get(digits_start), Some(b'+' | b'-'));
    if has_sign {
        digits_start += 1;
    }
    let end = digits_end(bytes, digits_start);
    let has_digits = end > digits_start;
    if !has_digits {
        return 0;
    }
    end - start
}

/// What a thumb drag or a track press reads: the scrollbar and thumb along
/// the axis and the viewport's sizes along it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DragTrack {
    /// The scrollbar's length.
    pub track_length: f64,
    /// The thumb's length.
    pub thumb_length: f64,
    /// The scrollbar's padding along the axis.
    pub padding: f64,
    /// The thumb's margins along the axis.
    pub thumb_margin: f64,
    /// The content's length: `scrollHeight` or `scrollWidth`.
    pub scroll_size: f64,
    /// The viewport's length: `clientHeight` or `clientWidth`.
    pub client_size: f64,
}

impl DragTrack {
    /// How far the thumb can travel.
    fn max_thumb_offset(self) -> f64 {
        self.track_length - self.thumb_length - self.padding - self.thumb_margin
    }

    /// How far the content can scroll.
    fn scroll_range(self) -> f64 {
        self.scroll_size - self.client_size
    }
}

/// The scroll position a thumb drag reaches once the pointer moved `delta`
/// pixels from where it pressed, at `start_scroll`. A track too short for
/// the thumb to travel keeps the start position.
pub fn drag_scroll(start_scroll: f64, delta: f64, track: DragTrack) -> f64 {
    let max_offset = track.max_thumb_offset();
    let ratio = drag_ratio(delta, max_offset);
    let range = track.scroll_range();
    start_scroll + ratio * range
}

fn drag_ratio(delta: f64, max_offset: f64) -> f64 {
    if max_offset <= 0.0 {
        return 0.0;
    }
    delta / max_offset
}

/// The scroll position a press on the track jumps to, which centres the
/// thumb under the pointer: `pointer` is the press's distance from the
/// track's start edge. `None` when the thumb cannot travel. Across a right
/// to left page the position counts down from 0.
pub fn track_press_scroll(
    pointer: f64,
    track: DragTrack,
    orientation: Orientation,
    rtl: bool,
) -> Option<f64> {
    let half_thumb = track.thumb_length / 2.0;
    let half_margin = track.thumb_margin / 2.0;
    let press = pointer - half_thumb - track.padding + half_margin;
    let max_offset = track.max_thumb_offset();
    if max_offset <= 0.0 {
        return None;
    }
    let ratio = press / max_offset;
    let range = track.scroll_range();
    let is_vertical = orientation == Orientation::Vertical;
    if is_vertical {
        return Some(ratio * range);
    }
    if rtl {
        let from_end = 1.0 - ratio;
        return Some(-from_end * range);
    }
    Some(ratio * range)
}

/// What a wheel turn over a scrollbar reads along its axis.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WheelInput {
    /// The wheel's delta along the axis.
    pub delta: f64,
    /// Whether Control is held, which zooms the page instead.
    pub zooms: bool,
    /// The viewport's scroll position along the axis.
    pub scroll: f64,
    /// The content's length.
    pub scroll_size: f64,
    /// The viewport's length.
    pub client_size: f64,
    /// Whether the axis is horizontal on a right to left page, which
    /// scrolls from 0 down.
    pub reversed: bool,
}

/// Where a wheel turn over a scrollbar scrolls the viewport, or `None`
/// when the page should have it: a zoom, no delta along the axis, or the
/// content already at the edge it turns toward.
pub fn wheel_scroll(input: WheelInput) -> Option<f64> {
    if input.zooms {
        return None;
    }
    if input.delta == 0.0 {
        return None;
    }
    let range = input.scroll_size - input.client_size;
    let (min_scroll, max_scroll) = wheel_bounds(range, input.reversed);
    let at_start = input.scroll <= min_scroll && input.delta < 0.0;
    let at_end = input.scroll >= max_scroll && input.delta > 0.0;
    let at_edge = at_start || at_end;
    if at_edge {
        return None;
    }
    let next = input.scroll + input.delta;
    let bounded = js_min(max_scroll, js_max(min_scroll, next));
    Some(bounded)
}

fn wheel_bounds(range: f64, reversed: bool) -> (f64, f64) {
    if reversed {
        return (-range, 0.0);
    }
    (0.0, range)
}

/// A scroll position: `scrollLeft` and `scrollTop`, or a pointer's
/// `clientX` and `clientY`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    /// Across.
    pub x: f64,
    /// Down.
    pub y: f64,
}

impl Point {
    /// The coordinate along `orientation`.
    pub fn along(self, orientation: Orientation) -> f64 {
        match orientation {
            Orientation::Horizontal => self.x,
            Orientation::Vertical => self.y,
        }
    }
}

/// The axes a scroll moved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScrolledAxes {
    /// It moved across.
    pub x: bool,
    /// It moved down.
    pub y: bool,
}

/// The last scroll position the user's scrolls reached, which tells the
/// axes each new one moves: `handleScroll`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollTracker {
    last: Point,
}

impl ScrollTracker {
    /// Records `next` and returns the axes that moved since the last one.
    pub fn scroll_to(&mut self, next: Point) -> ScrolledAxes {
        let moved_x = next.x - self.last.x != 0.0;
        let moved_y = next.y - self.last.y != 0.0;
        self.last = next;
        ScrolledAxes {
            x: moved_x,
            y: moved_y,
        }
    }
}

/// Whether a pointer press is the primary button's, the only one that
/// drags or jumps.
pub fn is_primary_press(button: i16) -> bool {
    button == 0
}

/// Whether the primary button is still held during a move. A move without
/// it means the release went missing.
pub fn holds_primary(buttons: u16) -> bool {
    buttons % 2 == 1
}

/// A thumb drag: the pointer that holds it, where it pressed and the
/// scroll position then, and the scroll snapping it turned off.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ThumbDrag {
    pointer: Option<i32>,
    orientation: Orientation,
    pressed_at: Point,
    scroll_at_press: Point,
    saved_snap: Option<String>,
}

impl ThumbDrag {
    /// A drag that holds no pointer yet, vertical as Base UI starts.
    pub fn new() -> Self {
        Self {
            orientation: Orientation::Vertical,
            ..Self::default()
        }
    }

    /// The pointer that holds the drag.
    pub fn pointer(&self) -> Option<i32> {
        self.pointer
    }

    /// The axis of the drag, or of the last one.
    pub fn orientation(&self) -> Orientation {
        self.orientation
    }

    /// Whether a new press may take the drag. A drag under way keeps it
    /// while its thumb still captures its pointer; without the capture its
    /// release went missing, and the new press takes over.
    pub fn may_press(&self, holds_capture: impl FnOnce(i32) -> bool) -> bool {
        let Some(pointer) = self.pointer else {
            return true;
        };
        !holds_capture(pointer)
    }

    /// Starts a drag by `pointer`, pressed at `client` while the viewport
    /// sat at `scroll`.
    pub fn press(&mut self, pointer: i32, orientation: Orientation, client: Point, scroll: Point) {
        self.pointer = Some(pointer);
        self.orientation = orientation;
        self.pressed_at = client;
        self.scroll_at_press = scroll;
    }

    /// Whether `pointer` holds the drag.
    pub fn is_held_by(&self, pointer: i32) -> bool {
        self.pointer == Some(pointer)
    }

    /// Ends the drag if `pointer` holds it, and tells whether it did.
    pub fn release(&mut self, pointer: i32) -> bool {
        let is_holder = self.is_held_by(pointer);
        if is_holder {
            self.pointer = None;
        }
        is_holder
    }

    /// How far the pointer moved along the drag's axis since the press.
    pub fn delta(&self, client: Point) -> f64 {
        let now = client.along(self.orientation);
        let then = self.pressed_at.along(self.orientation);
        now - then
    }

    /// The scroll position along the drag's axis at the press.
    pub fn start_scroll(&self) -> f64 {
        self.scroll_at_press.along(self.orientation)
    }

    /// Keeps the viewport's `scroll-snap-type` before a drag turns it off,
    /// unless one is kept already, and tells whether it kept it.
    pub fn save_snap(&mut self, current: &str) -> bool {
        let has_saved = self.saved_snap.is_some();
        if has_saved {
            return false;
        }
        self.saved_snap = Some(current.to_string());
        true
    }

    /// The `scroll-snap-type` to give back to the viewport, once.
    pub fn take_snap(&mut self) -> Option<String> {
        self.saved_snap.take()
    }
}

/// `Math.max(min, Math.min(value, max))`.
fn clamp(value: f64, min: f64, max: f64) -> f64 {
    js_max(min, js_min(value, max))
}

/// `Math.min`, which gives `NaN` when either side is.
fn js_min(a: f64, b: f64) -> f64 {
    let has_nan = a.is_nan() || b.is_nan();
    if has_nan {
        return f64::NAN;
    }
    a.min(b)
}

/// `Math.max`, which gives `NaN` when either side is.
fn js_max(a: f64, b: f64) -> f64 {
    let has_nan = a.is_nan() || b.is_nan();
    if has_nan {
        return f64::NAN;
    }
    a.max(b)
}

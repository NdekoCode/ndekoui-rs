use crate::Orientation;
use crate::js::js_number;

pub const SCROLL_TIMEOUT_MS: u64 = 500;

pub const SCROLL_END_MS: u64 = 100;

pub const MIN_THUMB_SIZE: f64 = 16.0;

const SCROLL_EDGE_TOLERANCE_PX: f64 = 1.0;

pub const ID_PREFIX: &str = "base-ui-";

pub const DISABLE_SCROLLBAR_CLASS: &str = "base-ui-disable-scrollbar";

pub const DISABLE_SCROLLBAR_STYLE: &str = ".base-ui-disable-scrollbar{scrollbar-width:none}.base-ui-disable-scrollbar::-webkit-scrollbar{display:none}";

pub const DISABLE_SCROLLBAR_PRECEDENCE: &str = "base-ui:low";

pub const VIEWPORT_STYLE: &str = "overflow:scroll";

pub const THUMB_HEIGHT_VAR: &str = "--scroll-area-thumb-height";

pub const THUMB_WIDTH_VAR: &str = "--scroll-area-thumb-width";

pub const OVERFLOW_VARS: [&str; 4] = [
    "--scroll-area-overflow-x-start",
    "--scroll-area-overflow-x-end",
    "--scroll-area-overflow-y-start",
    "--scroll-area-overflow-y-end",
];

pub const SNAP_NONE: &str = "none";

const VERTICAL: &str = "vertical";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HiddenState {
    pub x: bool,
    pub y: bool,
    pub corner: bool,
}

impl Default for HiddenState {
    fn default() -> Self {
        Self {
            x: true,
            y: true,
            corner: true,
        }
    }
}

impl HiddenState {
    pub fn hides(self, orientation: Orientation) -> bool {
        match orientation {
            Orientation::Horizontal => self.x,
            Orientation::Vertical => self.y,
        }
    }

    pub fn viewport_tab_index(self) -> i32 {
        let fits = self.x && self.y;
        if fits {
            return -1;
        }
        0
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OverflowEdges {
    pub x_start: bool,
    pub x_end: bool,
    pub y_start: bool,
    pub y_end: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EdgeThresholds {
    pub x_start: f64,
    pub x_end: f64,
    pub y_start: f64,
    pub y_end: f64,
}

impl EdgeThresholds {
    pub fn uniform(threshold: f64) -> Self {
        Self {
            x_start: threshold,
            x_end: threshold,
            y_start: threshold,
            y_end: threshold,
        }
    }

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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewportMetrics {
    pub scroll_width: f64,
    pub scroll_height: f64,
    pub client_width: f64,
    pub client_height: f64,
    pub scroll_left: f64,
    pub scroll_top: f64,
}

impl ViewportMetrics {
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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BarMetrics {
    pub length: f64,
    pub thickness: f64,
    pub padding: f64,
    pub thumb_margin: Option<f64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LayoutInput {
    pub viewport: ViewportMetrics,
    pub bar_x: Option<BarMetrics>,
    pub bar_y: Option<BarMetrics>,
    pub corner_size: Size,
    pub thresholds: EdgeThresholds,
    pub rtl: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThumbPlace {
    pub offset: f64,
    pub overscroll_size: Option<f64>,
}

impl ThumbPlace {
    pub fn transform(self, orientation: Orientation) -> String {
        let offset = js_number(self.offset);
        match orientation {
            Orientation::Vertical => format!("translate3d(0,{offset}px,0)"),
            Orientation::Horizontal => format!("translate3d({offset}px,0,0)"),
        }
    }

    pub fn size_value(self) -> String {
        let Some(size) = self.overscroll_size else {
            return String::new();
        };
        pixels(size)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThumbLayout {
    pub hidden: HiddenState,
    pub thumb_size: Size,
    pub thumb_x: Option<ThumbPlace>,
    pub thumb_y: Option<ThumbPlace>,
    pub overflow: [f64; 4],
    pub corner_size: Size,
    pub edges: OverflowEdges,
}

impl ThumbLayout {
    pub fn overflow_values(&self) -> [(&'static str, String); 4] {
        let mut values: [(&'static str, String); 4] = Default::default();
        for (index, name) in OVERFLOW_VARS.iter().enumerate() {
            let value = pixels(self.overflow[index]);
            values[index] = (name, value);
        }
        values
    }
}

pub fn pixels(value: f64) -> String {
    let number = js_number(value);
    format!("{number}px")
}

fn react_length(value: f64) -> String {
    let is_zero = value == 0.0;
    if is_zero {
        return "0".to_string();
    }
    pixels(value)
}

pub fn hidden_state(viewport: &ViewportMetrics) -> HiddenState {
    let y = viewport.client_height >= viewport.scroll_height;
    let x = viewport.client_width >= viewport.scroll_width;
    let corner = y || x;
    HiddenState { x, y, corner }
}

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

fn distances(is_hidden: bool, from_start: f64, max: f64) -> (f64, f64) {
    if is_hidden {
        return (0.0, 0.0);
    }
    let from_end = max - from_start;
    (from_start, from_end)
}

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

#[derive(Clone, Copy)]
struct ThumbTrack {
    max_scroll: f64,
    content: f64,
    size: f64,
    max_offset: f64,
}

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

pub fn root_style(corner: Size) -> String {
    let height = pixels(corner.height);
    let width = pixels(corner.width);
    format!(
        "position:relative;--scroll-area-corner-height:{height};--scroll-area-corner-width:{width}"
    )
}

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

pub fn thumb_visibility(is_measured: bool) -> Option<&'static str> {
    if is_measured {
        return None;
    }
    Some("hidden")
}

pub fn thumb_size_property(orientation: Orientation) -> (&'static str, &'static str) {
    match orientation {
        Orientation::Vertical => ("height", "var(--scroll-area-thumb-height)"),
        Orientation::Horizontal => ("width", "var(--scroll-area-thumb-width)"),
    }
}

pub fn thumb_size_var(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Vertical => THUMB_HEIGHT_VAR,
        Orientation::Horizontal => THUMB_WIDTH_VAR,
    }
}

pub fn corner_style(size: Size) -> String {
    let width = react_length(size.width);
    let height = react_length(size.height);
    format!("position:absolute;bottom:0;inset-inline-end:0;width:{width};height:{height}")
}

pub fn orientation_named(value: Option<&str>) -> Orientation {
    let is_vertical = value == Some(VERTICAL);
    if is_vertical {
        return Orientation::Vertical;
    }
    Orientation::Horizontal
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spacing {
    Padding,
    Margin,
}

// NOTE: Across, the start margin counts twice: Safari misreports the end in right to left pages.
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

pub fn parse_float(text: &str) -> f64 {
    let trimmed = text.trim_start();
    let length = number_prefix_length(trimmed);
    let prefix = &trimmed[..length];
    let parsed = prefix.parse::<f64>();
    parsed.unwrap_or(f64::NAN)
}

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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DragTrack {
    pub track_length: f64,
    pub thumb_length: f64,
    pub padding: f64,
    pub thumb_margin: f64,
    pub scroll_size: f64,
    pub client_size: f64,
}

impl DragTrack {
    fn max_thumb_offset(self) -> f64 {
        self.track_length - self.thumb_length - self.padding - self.thumb_margin
    }

    fn scroll_range(self) -> f64 {
        self.scroll_size - self.client_size
    }
}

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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WheelInput {
    pub delta: f64,
    pub zooms: bool,
    pub scroll: f64,
    pub scroll_size: f64,
    pub client_size: f64,
    pub reversed: bool,
}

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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn along(self, orientation: Orientation) -> f64 {
        match orientation {
            Orientation::Horizontal => self.x,
            Orientation::Vertical => self.y,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScrolledAxes {
    pub x: bool,
    pub y: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollTracker {
    last: Point,
}

impl ScrollTracker {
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

pub fn is_primary_press(button: i16) -> bool {
    button == 0
}

pub fn holds_primary(buttons: u16) -> bool {
    buttons % 2 == 1
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ThumbDrag {
    pointer: Option<i32>,
    orientation: Orientation,
    pressed_at: Point,
    scroll_at_press: Point,
    saved_snap: Option<String>,
}

impl ThumbDrag {
    pub fn new() -> Self {
        Self {
            orientation: Orientation::Vertical,
            ..Self::default()
        }
    }

    pub fn pointer(&self) -> Option<i32> {
        self.pointer
    }

    pub fn orientation(&self) -> Orientation {
        self.orientation
    }

    pub fn may_press(&self, holds_capture: impl FnOnce(i32) -> bool) -> bool {
        let Some(pointer) = self.pointer else {
            return true;
        };
        !holds_capture(pointer)
    }

    pub fn press(&mut self, pointer: i32, orientation: Orientation, client: Point, scroll: Point) {
        self.pointer = Some(pointer);
        self.orientation = orientation;
        self.pressed_at = client;
        self.scroll_at_press = scroll;
    }

    pub fn is_held_by(&self, pointer: i32) -> bool {
        self.pointer == Some(pointer)
    }

    pub fn release(&mut self, pointer: i32) -> bool {
        let is_holder = self.is_held_by(pointer);
        if is_holder {
            self.pointer = None;
        }
        is_holder
    }

    pub fn delta(&self, client: Point) -> f64 {
        let now = client.along(self.orientation);
        let then = self.pressed_at.along(self.orientation);
        now - then
    }

    pub fn start_scroll(&self) -> f64 {
        self.scroll_at_press.along(self.orientation)
    }

    pub fn save_snap(&mut self, current: &str) -> bool {
        let has_saved = self.saved_snap.is_some();
        if has_saved {
            return false;
        }
        self.saved_snap = Some(current.to_string());
        true
    }

    pub fn take_snap(&mut self) -> Option<String> {
        self.saved_snap.take()
    }
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    js_max(min, js_min(value, max))
}

fn js_min(a: f64, b: f64) -> f64 {
    let has_nan = a.is_nan() || b.is_nan();
    if has_nan {
        return f64::NAN;
    }
    a.min(b)
}

fn js_max(a: f64, b: f64) -> f64 {
    let has_nan = a.is_nan() || b.is_nan();
    if has_nan {
        return f64::NAN;
    }
    a.max(b)
}

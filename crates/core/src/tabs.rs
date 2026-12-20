use crate::Orientation;
use crate::composite::{CompositeOptions, CompositeOrientation};
use crate::js::{js_number, js_round};

const NONE: &str = "none";
const LEFT: &str = "left";
const RIGHT: &str = "right";
const UP: &str = "up";
const DOWN: &str = "down";
const NO_TRANSFORM: &str = "none";
const MATRIX: &str = "matrix(";
const MATRIX_3D: &str = "matrix3d(";
const MATRIX_SEPARATOR: &str = ", ";
const PERCENT: char = '%';
const MAX_LAYOUT_ROUNDING_ERROR: f64 = 2.0;
const MATRIX_2D_VALUES: usize = 6;
const MATRIX_3D_VALUES: usize = 16;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActivationDirection {
    #[default]
    None,
    Left,
    Right,
    Up,
    Down,
}

impl ActivationDirection {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => NONE,
            Self::Left => LEFT,
            Self::Right => RIGHT,
            Self::Up => UP,
            Self::Down => DOWN,
        }
    }

    fn backward(orientation: Orientation) -> Self {
        match orientation {
            Orientation::Horizontal => Self::Left,
            Orientation::Vertical => Self::Up,
        }
    }

    fn forward(orientation: Orientation) -> Self {
        match orientation {
            Orientation::Horizontal => Self::Right,
            Orientation::Vertical => Self::Down,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChosenTab<'a> {
    pub value: &'a str,
    pub edge: Option<f64>,
}

pub fn activation_direction(
    orientation: Orientation,
    last: Option<ChosenTab>,
    next: Option<ChosenTab>,
) -> ActivationDirection {
    let (Some(last), Some(next)) = (last, next) else {
        return ActivationDirection::None;
    };
    let (Some(last_edge), Some(next_edge)) = (last.edge, next.edge) else {
        return direction_of_values(orientation, last, next);
    };
    if next_edge < last_edge {
        return ActivationDirection::backward(orientation);
    }
    if next_edge > last_edge {
        return ActivationDirection::forward(orientation);
    }
    ActivationDirection::None
}

fn direction_of_values(
    orientation: Orientation,
    last: ChosenTab,
    next: ChosenTab,
) -> ActivationDirection {
    let both_missing = last.edge.is_none() && next.edge.is_none();
    if both_missing {
        return ActivationDirection::None;
    }
    let lies_forward = next.value > last.value;
    if lies_forward {
        return ActivationDirection::forward(orientation);
    }
    ActivationDirection::backward(orientation)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TabStanding {
    pub is_chosen: bool,
    pub is_highlighted: bool,
    pub has_focus_in_list: bool,
    pub is_disabled: bool,
}

pub fn highlight_follows_choice(tab: TabStanding) -> bool {
    let needs_move = tab.is_chosen && !tab.is_highlighted;
    let is_free = !tab.has_focus_in_list && !tab.is_disabled;
    needs_move && is_free
}

pub fn list_options(orientation: Orientation, loop_focus: bool) -> CompositeOptions {
    CompositeOptions {
        orientation: arrows_of(orientation),
        loops: loop_focus,
        home_and_end: true,
        rtl: false,
        ignores_modifiers: false,
    }
}

fn arrows_of(orientation: Orientation) -> CompositeOrientation {
    match orientation {
        Orientation::Horizontal => CompositeOrientation::Horizontal,
        Orientation::Vertical => CompositeOrientation::Vertical,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TabReading {
    pub layout_left: f64,
    pub layout_top: f64,
    pub rect_left: f64,
    pub rect_top: f64,
    pub transform: String,
    pub translate: String,
    pub size: CssSize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListReading {
    pub size: CssSize,
    pub rect_width: f64,
    pub rect_height: f64,
    pub scroll_left: f64,
    pub scroll_top: f64,
    pub client_left: f64,
    pub client_top: f64,
    pub scroll_width: f64,
    pub scroll_height: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CssSize {
    pub css_width: String,
    pub css_height: String,
    pub offset_width: f64,
    pub offset_height: f64,
}

impl CssSize {
    pub fn dimensions(&self) -> (f64, f64) {
        let width = number_or_zero(&self.css_width);
        let height = number_or_zero(&self.css_height);
        let width_misses = js_round(width) != self.offset_width;
        let height_misses = js_round(height) != self.offset_height;
        let should_fall_back = width_misses || height_misses;
        if should_fall_back {
            return (self.offset_width, self.offset_height);
        }
        (width, height)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IndicatorBox {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
    pub width: f64,
    pub height: f64,
}

impl IndicatorBox {
    pub fn is_drawn(&self) -> bool {
        let has_width = self.width > 0.0;
        let has_height = self.height > 0.0;
        has_width && has_height
    }

    pub fn style(&self) -> String {
        let declarations = [
            ("--active-tab-left", self.left),
            ("--active-tab-right", self.right),
            ("--active-tab-top", self.top),
            ("--active-tab-bottom", self.bottom),
            ("--active-tab-width", self.width),
            ("--active-tab-height", self.height),
        ];
        let written = declarations.map(declaration_of);
        written.join(";")
    }
}

fn declaration_of((name, pixels): (&str, f64)) -> String {
    let number = js_number(pixels);
    format!("{name}:{number}px")
}

pub fn indicator_box(tab: &TabReading, list: &ListReading) -> IndicatorBox {
    let (width, height) = tab.size.dimensions();
    let (list_width, list_height) = list.size.dimensions();
    let scale_x = scale_of(list.rect_width, list_width);
    let scale_y = scale_of(list.rect_height, list_height);
    let rect_left = tab.rect_left / scale_x + list.scroll_left - list.client_left;
    let rect_top = tab.rect_top / scale_y + list.scroll_top - list.client_top;
    let (translate_x, translate_y) = translation_of(tab);
    let gap_x = rect_left - translate_x - tab.layout_left;
    let gap_y = rect_top - translate_y - tab.layout_top;
    let agrees_x = gap_x.abs() <= MAX_LAYOUT_ROUNDING_ERROR;
    let agrees_y = gap_y.abs() <= MAX_LAYOUT_ROUNDING_ERROR;
    let follows_box = agrees_x && agrees_y;
    let mut left = tab.layout_left;
    let mut top = tab.layout_top;
    if follows_box {
        left = rect_left;
        top = rect_top;
    }
    IndicatorBox {
        left,
        right: list.scroll_width - left - width,
        top,
        bottom: list.scroll_height - top - height,
        width,
        height,
    }
}

fn scale_of(drawn: f64, css: f64) -> f64 {
    let has_size = css > 0.0;
    if !has_size {
        return 1.0;
    }
    drawn / css
}

fn translation_of(tab: &TabReading) -> (f64, f64) {
    let (matrix_x, matrix_y) = matrix_translation(&tab.transform);
    let (translate_x, translate_y) = translate_lengths(&tab.translate, &tab.size);
    (matrix_x + translate_x, matrix_y + translate_y)
}

fn matrix_translation(transform: &str) -> (f64, f64) {
    let has_none = transform.is_empty() || transform == NO_TRANSFORM;
    if has_none {
        return (0.0, 0.0);
    }
    let Some(values) = matrix_values(transform) else {
        return (0.0, 0.0);
    };
    let count = values.len();
    if count == MATRIX_2D_VALUES {
        return (values[4], values[5]);
    }
    if count == MATRIX_3D_VALUES {
        return (values[12], values[13]);
    }
    (0.0, 0.0)
}

fn matrix_values(transform: &str) -> Option<Vec<f64>> {
    let start_2d = transform.find(MATRIX).map(|start| start + MATRIX.len());
    let start_3d = transform
        .find(MATRIX_3D)
        .map(|start| start + MATRIX_3D.len());
    let start = start_2d.or(start_3d)?;
    let rest = &transform[start..];
    let end = rest.find(')')?;
    let inside = &rest[..end];
    let pieces = inside.split(MATRIX_SEPARATOR);
    let values = pieces.map(parse_float);
    Some(values.collect())
}

fn translate_lengths(translate: &str, size: &CssSize) -> (f64, f64) {
    let has_none = translate.is_empty() || translate == NO_TRANSFORM;
    if has_none {
        return (0.0, 0.0);
    }
    let mut parts = translate.split(' ');
    let first = parts.next().unwrap_or_default();
    let second = parts.next().unwrap_or_default();
    let x = length_of(first, size.offset_width);
    let y = length_of(second, size.offset_height);
    (x, y)
}

fn length_of(value: &str, reference: f64) -> f64 {
    if value.is_empty() {
        return 0.0;
    }
    let number = parse_float(value);
    let is_finite = number.is_finite();
    if !is_finite {
        return 0.0;
    }
    let is_percentage = value.ends_with(PERCENT);
    if is_percentage {
        return number / 100.0 * reference;
    }
    number
}

fn number_or_zero(text: &str) -> f64 {
    let number = parse_float(text);
    let is_number = !number.is_nan();
    if is_number {
        return number;
    }
    0.0
}

fn parse_float(text: &str) -> f64 {
    let trimmed = text.trim_start();
    let length = number_prefix_length(trimmed);
    let prefix = &trimmed[..length];
    prefix.parse::<f64>().unwrap_or(f64::NAN)
}

fn number_prefix_length(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut end = 0;
    let has_sign = matches!(bytes.first(), Some(b'+' | b'-'));
    if has_sign {
        end += 1;
    }
    let integer_end = digits_end(bytes, end);
    let mut digit_count = integer_end - end;
    end = integer_end;
    let has_point = bytes.get(end) == Some(&b'.');
    if has_point {
        let fraction_end = digits_end(bytes, end + 1);
        digit_count += fraction_end - end - 1;
        end = fraction_end;
    }
    let has_digits = digit_count > 0;
    if !has_digits {
        return 0;
    }
    exponent_end(bytes, end)
}

fn digits_end(bytes: &[u8], start: usize) -> usize {
    let mut end = start;
    while bytes.get(end).is_some_and(u8::is_ascii_digit) {
        end += 1;
    }
    end
}

fn exponent_end(bytes: &[u8], start: usize) -> usize {
    let has_marker = matches!(bytes.get(start), Some(b'e' | b'E'));
    if !has_marker {
        return start;
    }
    let mut digits_start = start + 1;
    let has_sign = matches!(bytes.get(digits_start), Some(b'+' | b'-'));
    if has_sign {
        digits_start += 1;
    }
    let end = digits_end(bytes, digits_start);
    let has_digits = end > digits_start;
    if !has_digits {
        return start;
    }
    end
}

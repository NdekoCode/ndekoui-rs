//! The slider of Base UI 1.9.0, without a DOM: the values a slider holds,
//! how a key or a pointer moves a thumb, how the thumbs of a range meet, and
//! the inline styles that place the indicator and the thumbs. Each flavour
//! reads the page and applies the answers.

use crate::js::{js_number, js_to_fixed};
use crate::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};

/// The digits Base UI keeps once two thumbs have been pushed apart.
const PUSHED_DIGITS: u8 = 12;

/// How close a pointer must come to a neighbour for the thumbs to swap.
const SWAP_EPSILON: f64 = 1e-7;

/// How many pointer moves turn a press into a drag: Base UI's
/// `INTENTIONAL_DRAG_COUNT_THRESHOLD`.
pub const INTENTIONAL_DRAG_COUNT: u32 = 2;

/// What happens when a dragged thumb reaches its neighbour, as Base UI's
/// `thumbCollisionBehavior`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThumbCollision {
    /// The dragged thumb pushes its neighbours along.
    #[default]
    Push,
    /// The thumbs trade places, and the drag carries on with the other one.
    Swap,
    /// The dragged thumb stops at its neighbour.
    None,
}

/// Why a slider's values changed, as Base UI's
/// `SliderRootChangeEventReason`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SliderChangeReason {
    /// A thumb's input changed, as a screen reader moves it.
    InputChange,
    /// A press on the control moved the closest thumb there.
    TrackPress,
    /// A pointer dragged a thumb.
    Drag,
    /// A key moved a thumb.
    Keyboard,
}

/// The bounds and the steps of a slider.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderRange {
    /// The smallest value.
    pub min: f64,
    /// The largest value.
    pub max: f64,
    /// The step every value lands on.
    pub step: f64,
    /// The step of Page Up, Page Down and the arrows with Shift.
    pub large_step: f64,
    /// How many steps two thumbs of a range keep between them.
    pub min_steps_between_values: f64,
}

impl Default for SliderRange {
    fn default() -> Self {
        Self {
            min: 0.0,
            max: 100.0,
            step: 1.0,
            large_step: 10.0,
            min_steps_between_values: 0.0,
        }
    }
}

impl SliderRange {
    /// The distance two thumbs of a range keep between them.
    pub fn min_distance(&self) -> f64 {
        self.step * self.min_steps_between_values
    }
}

/// `value` held between `min` and `max`.
pub fn clamp(value: f64, min: f64, max: f64) -> f64 {
    let floored = value.max(min);
    floored.min(max)
}

/// The values a slider shows: each held inside the range, a range's in
/// ascending order, as Base UI's `SliderRoot` reads its value.
pub fn shown_values(values: &[f64], range: &SliderRange) -> Vec<f64> {
    let mut shown: Vec<f64> = values
        .iter()
        .map(|value| clamp(*value, range.min, range.max))
        .collect();
    shown.sort_by(f64::total_cmp);
    shown
}

/// Base UI's `valueToPercent`: where `value` sits between `min` and `max`,
/// from 0 to 100.
pub fn value_to_percent(value: f64, min: f64, max: f64) -> f64 {
    let span = max - min;
    let travelled = (value - min) * 100.0;
    travelled / span
}

/// Base UI's `getDecimalPrecision`: how many decimals `number` writes.
pub fn decimal_precision(number: f64) -> usize {
    if number == 0.0 {
        return 0;
    }
    let is_small = number.abs() < 1.0;
    if is_small {
        return small_decimal_precision(number);
    }
    let written = js_number(number);
    let decimals = written.split_once('.');
    match decimals {
        Some((_, decimal_part)) => decimal_part.len(),
        None => 0,
    }
}

/// The decimals of a number between -1 and 1, read from its exponential
/// form: `0.005` is `5e-3`, three decimals.
fn small_decimal_precision(number: f64) -> usize {
    let exponential = format!("{:e}", number.abs());
    let Some((mantissa, exponent)) = exponential.split_once('e') else {
        return 0;
    };
    let mantissa_decimals = match mantissa.split_once('.') {
        Some((_, decimal_part)) => decimal_part.len(),
        None => 0,
    };
    let exponent_value: i64 = exponent.parse().unwrap_or(0);
    let shift = exponent_value.unsigned_abs() as usize;
    mantissa_decimals + shift
}

/// Base UI's `roundValueToStep`: the step nearest `value`, counted from
/// `min`, written with as many decimals as the step and `min` need.
pub fn round_value_to_step(value: f64, step: f64, min: f64) -> f64 {
    let steps = ((value - min) / step).round();
    let nearest = steps * step + min;
    let step_digits = decimal_precision(step);
    let min_digits = decimal_precision(min);
    let digits = step_digits.max(min_digits);
    fixed(nearest, digits)
}

/// `value` rounded as JavaScript's `Number(value.toFixed(digits))` does.
fn fixed(value: f64, digits: usize) -> f64 {
    let capped = digits.min(100);
    let digits_u8 = u8::try_from(capped).unwrap_or(100);
    let written = js_to_fixed(value, digits_u8);
    written.parse().unwrap_or(value)
}

/// Base UI's `getSliderValue`: the values once the thumb at `index` takes
/// `input`, kept between its neighbours.
pub fn slider_value(input: f64, index: usize, values: &[f64], range: &SliderRange) -> Vec<f64> {
    let clamped = clamp(input, range.min, range.max);
    let is_range = values.len() > 1;
    if !is_range {
        return vec![clamped];
    }
    let mut output = values.to_vec();
    let lower = neighbour_before(values, index).unwrap_or(f64::NEG_INFINITY);
    let upper = neighbour_after(values, index).unwrap_or(f64::INFINITY);
    output[index] = clamp(clamped, lower, upper);
    output.sort_by(f64::total_cmp);
    output
}

fn neighbour_before(values: &[f64], index: usize) -> Option<f64> {
    let before = index.checked_sub(1)?;
    values.get(before).copied()
}

fn neighbour_after(values: &[f64], index: usize) -> Option<f64> {
    let after = index + 1;
    values.get(after).copied()
}

/// Base UI's `validateMinimumDistance`: whether the thumbs keep the
/// distance the range asks between them.
pub fn keeps_min_distance(values: &[f64], range: &SliderRange) -> bool {
    let min_distance = range.min_distance();
    values.windows(2).all(|pair| {
        let distance = (pair[0] - pair[1]).abs();
        distance >= min_distance
    })
}

/// A key that moves a thumb.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SliderKey {
    /// ArrowUp.
    ArrowUp,
    /// ArrowDown.
    ArrowDown,
    /// ArrowLeft.
    ArrowLeft,
    /// ArrowRight.
    ArrowRight,
    /// PageUp.
    PageUp,
    /// PageDown.
    PageDown,
    /// Home.
    Home,
    /// End.
    End,
}

impl SliderKey {
    /// The key of a `KeyboardEvent.key`, when it moves a thumb.
    pub fn from_key(key: &str) -> Option<Self> {
        let found = match key {
            "ArrowUp" => Self::ArrowUp,
            "ArrowDown" => Self::ArrowDown,
            "ArrowLeft" => Self::ArrowLeft,
            "ArrowRight" => Self::ArrowRight,
            "PageUp" => Self::PageUp,
            "PageDown" => Self::PageDown,
            "Home" => Self::Home,
            "End" => Self::End,
            _ => return None,
        };
        Some(found)
    }

    /// Whether the key belongs to Base UI's composite keys, whose events the
    /// thumb keeps from its parents: every key but Page Up and Page Down.
    pub fn is_composite(self) -> bool {
        let is_page_up = self == Self::PageUp;
        let is_page_down = self == Self::PageDown;
        let is_page = is_page_up || is_page_down;
        !is_page
    }
}

/// What a thumb reads when a key is pressed on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyPress {
    /// The key.
    pub key: SliderKey,
    /// Whether Shift is held, which moves by the large step.
    pub shift: bool,
    /// Whether the page reads right to left, which turns the horizontal
    /// arrows around.
    pub rtl: bool,
}

/// The value a key press gives the thumb at `index`, as Base UI's
/// `SliderThumb` reads its keys.
pub fn key_value(press: KeyPress, index: usize, values: &[f64], range: &SliderRange) -> f64 {
    let thumb_value = values.get(index).copied().unwrap_or(range.min);
    let is_range = values.len() > 1;
    let gap = range.step * range.min_steps_between_values;
    match press.key {
        SliderKey::Home => {
            let before = neighbour_before(values, index);
            match before {
                Some(neighbour) if is_range => neighbour + gap,
                _ => range.min,
            }
        }
        SliderKey::End => {
            let after = neighbour_after(values, index);
            match after {
                Some(neighbour) if is_range => neighbour - gap,
                _ => range.max,
            }
        }
        _ => stepped_value(press, thumb_value, range),
    }
}

/// The value an arrow or a page key gives a thumb at `thumb_value`.
fn stepped_value(press: KeyPress, thumb_value: f64, range: &SliderRange) -> f64 {
    let direction = key_direction(press);
    let increment = key_increment(press, range);
    let rounded = round_value_to_step(thumb_value, range.step, range.min);
    let moved = rounded + increment * direction;
    let rounded_digits = decimal_precision(rounded);
    let step_digits = decimal_precision(range.step);
    let digits = rounded_digits.max(step_digits);
    let written = fixed(moved, digits);
    clamp(written, range.min, range.max)
}

fn key_direction(press: KeyPress) -> f64 {
    match press.key {
        SliderKey::ArrowUp | SliderKey::PageUp => 1.0,
        SliderKey::ArrowDown | SliderKey::PageDown => -1.0,
        SliderKey::ArrowRight => forward_unless(press.rtl),
        SliderKey::ArrowLeft => -forward_unless(press.rtl),
        SliderKey::Home | SliderKey::End => 0.0,
    }
}

fn forward_unless(rtl: bool) -> f64 {
    if rtl {
        return -1.0;
    }
    1.0
}

fn key_increment(press: KeyPress, range: &SliderRange) -> f64 {
    let is_page_up = press.key == SliderKey::PageUp;
    let is_page_down = press.key == SliderKey::PageDown;
    let is_page = is_page_up || is_page_down;
    let is_large = is_page || press.shift;
    if is_large {
        return range.large_step;
    }
    range.step
}

/// The box of a slider's control, and where a pointer pressed it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ControlGeometry {
    /// The control's left edge, in viewport pixels.
    pub left: f64,
    /// The control's right edge.
    pub right: f64,
    /// The control's bottom edge.
    pub bottom: f64,
    /// The control's width.
    pub width: f64,
    /// The control's height.
    pub height: f64,
    /// The border and padding at the start of the axis (inline start, or
    /// top when vertical).
    pub offset_start: f64,
    /// The border and padding at the end of the axis (inline end, or
    /// bottom when vertical).
    pub offset_end: f64,
    /// Whether the slider runs from bottom to top.
    pub vertical: bool,
    /// Whether the page reads right to left.
    pub rtl: bool,
}

/// The value under a pointer at `x`, `y` on the control, as Base UI's
/// `getFingerState` reads it: rounded to the step and held in the range.
/// `thumb_offset` is how far from the pressed thumb's centre the pointer
/// went down.
pub fn pointer_value(
    geometry: &ControlGeometry,
    x: f64,
    y: f64,
    thumb_offset: f64,
    range: &SliderRange,
) -> f64 {
    let control_size = control_size(geometry);
    let finger_x = x - thumb_offset;
    let finger_y = y - thumb_offset;
    let value_size = travelled_size(geometry, finger_x, finger_y);
    let share = value_size / control_size;
    let rescaled = clamp(share, 0.0, 1.0);
    let span = range.max - range.min;
    let raw = span * rescaled + range.min;
    let rounded = round_value_to_step(raw, range.step, range.min);
    clamp(rounded, range.min, range.max)
}

fn control_size(geometry: &ControlGeometry) -> f64 {
    let size = axis_size(geometry);
    let offsets = geometry.offset_start + geometry.offset_end;
    size - offsets
}

fn axis_size(geometry: &ControlGeometry) -> f64 {
    if geometry.vertical {
        return geometry.height;
    }
    geometry.width
}

fn travelled_size(geometry: &ControlGeometry, finger_x: f64, finger_y: f64) -> f64 {
    if geometry.vertical {
        let from_bottom = geometry.bottom - finger_y;
        return from_bottom - geometry.offset_end;
    }
    let from_start = horizontal_distance(geometry, finger_x);
    from_start - geometry.offset_start
}

fn horizontal_distance(geometry: &ControlGeometry, finger_x: f64) -> f64 {
    if geometry.rtl {
        return geometry.right - finger_x;
    }
    finger_x - geometry.left
}

/// The thumb a press on the control moves, as Base UI's `startPressing`
/// picks it. `pressed` is the thumb under the pointer, if any; a thumb at
/// the maximum hands the press to the first thumb stacked on it. Off the
/// thumbs, the closest enabled thumb wins, the last of equals.
/// `distances` holds each thumb's distance to the pointer, `None` for a
/// disabled thumb.
pub fn pressed_thumb(
    pressed: Option<usize>,
    values: &[f64],
    max: f64,
    distances: &[Option<f64>],
) -> Option<usize> {
    let on_thumb = pressed.filter(|index| *index < values.len());
    if let Some(index) = on_thumb {
        return Some(first_at_max(index, values, max));
    }
    let mut closest: Option<(usize, f64)> = None;
    for (index, distance) in distances.iter().enumerate() {
        let Some(distance) = *distance else {
            continue;
        };
        let is_closer = match closest {
            Some((_, best)) => distance <= best,
            None => true,
        };
        if is_closer {
            closest = Some((index, distance));
        }
    }
    closest.map(|(index, _)| index)
}

fn first_at_max(index: usize, values: &[f64], max: f64) -> usize {
    let is_at_max = values[index] == max;
    if !is_at_max {
        return index;
    }
    let mut candidate = index;
    while candidate > 0 {
        let below_is_at_max = values[candidate - 1] == max;
        if !below_is_at_max {
            break;
        }
        candidate -= 1;
    }
    candidate
}

/// Base UI's `getPushedThumbValues`: the values once the thumb at `index`
/// moves to `next_value`, pushing its neighbours along while they keep the
/// range's distance, and letting them come back towards `initial` (the
/// values when the drag started).
pub fn pushed_values(
    values: &[f64],
    index: usize,
    next_value: f64,
    range: &SliderRange,
    initial: Option<&[f64]>,
) -> Vec<f64> {
    let mut next = values.to_vec();
    let gap = range.min_distance();
    let last = next.len() - 1;
    let baseline = initial.unwrap_or(values);
    let before_count = index as f64;
    let after_count = (last - index) as f64;
    let index_min = range.min + before_count * gap;
    let index_max = range.max - after_count * gap;
    next[index] = clamp(next_value, index_min, index_max);
    for position in index + 1..=last {
        let min_allowed = next[position - 1] + gap;
        let remaining = (last - position) as f64;
        let max_allowed = range.max - remaining * gap;
        let initial_value = baseline[position];
        let mut candidate = next[position].max(min_allowed);
        if initial_value < candidate {
            candidate = initial_value.max(min_allowed);
        }
        next[position] = clamp(candidate, min_allowed, max_allowed);
    }
    for position in (0..index).rev() {
        let max_allowed = next[position + 1] - gap;
        let preceding = position as f64;
        let min_allowed = range.min + preceding * gap;
        let initial_value = baseline[position];
        let mut candidate = next[position].min(max_allowed);
        if initial_value > candidate {
            candidate = initial_value.min(max_allowed);
        }
        next[position] = clamp(candidate, min_allowed, max_allowed);
    }
    next.iter()
        .map(|value| fixed(*value, PUSHED_DIGITS.into()))
        .collect()
}

/// Where a dragged thumb's move leads.
#[derive(Clone, Debug, PartialEq)]
pub struct CollisionOutcome {
    /// The values after the move.
    pub values: Vec<f64>,
    /// The thumb the drag now moves.
    pub thumb_index: usize,
    /// Whether the drag moved on to another thumb, which then takes the
    /// focus.
    pub did_swap: bool,
}

/// What a dragged thumb meets.
#[derive(Clone, Copy, Debug)]
pub struct CollisionInput<'a> {
    /// The values the slider shows.
    pub values: &'a [f64],
    /// The values the last move of this drag gave, if any.
    pub current: Option<&'a [f64]>,
    /// The values when the drag started, if any.
    pub initial: Option<&'a [f64]>,
    /// The dragged thumb.
    pub pressed_index: usize,
    /// The value under the pointer.
    pub next_value: f64,
}

/// Base UI's `resolveThumbCollision`: the values once the dragged thumb
/// moves to the pointer's value, as `behavior` settles its meeting with a
/// neighbour.
pub fn resolve_thumb_collision(
    behavior: ThumbCollision,
    input: CollisionInput<'_>,
    range: &SliderRange,
) -> CollisionOutcome {
    let active = input.current.unwrap_or(input.values);
    let baseline = input.initial.unwrap_or(input.values);
    let pressed_index = input.pressed_index;
    let is_range = active.len() > 1;
    if !is_range {
        return CollisionOutcome {
            values: vec![input.next_value],
            thumb_index: 0,
            did_swap: false,
        };
    }
    if behavior == ThumbCollision::Push {
        let values = pushed_values(active, pressed_index, input.next_value, range, None);
        return CollisionOutcome {
            values,
            thumb_index: pressed_index,
            did_swap: false,
        };
    }
    let gap = range.min_distance();
    let mut candidates = active.to_vec();
    let previous = neighbour_before(&candidates, pressed_index);
    let following = neighbour_after(&candidates, pressed_index);
    let lower = previous.map_or(range.min, |value| value + gap);
    let upper = following.map_or(range.max, |value| value - gap);
    let clamped = clamp(input.next_value, lower, upper);
    let pressed_value = fixed(clamped, PUSHED_DIGITS.into());
    candidates[pressed_index] = pressed_value;
    let stays = CollisionOutcome {
        values: candidates.clone(),
        thumb_index: pressed_index,
        did_swap: false,
    };
    if behavior == ThumbCollision::None {
        return stays;
    }
    let swap = SwapInput {
        active,
        baseline,
        candidates: &candidates,
        pressed_index,
        pressed_value,
        next_value: input.next_value,
        previous,
        following,
    };
    swapped(swap, range).unwrap_or(stays)
}

struct SwapInput<'a> {
    active: &'a [f64],
    baseline: &'a [f64],
    candidates: &'a [f64],
    pressed_index: usize,
    pressed_value: f64,
    next_value: f64,
    previous: Option<f64>,
    following: Option<f64>,
}

/// The swap branch of `resolveThumbCollision`, when the pointer passed a
/// neighbour.
fn swapped(input: SwapInput<'_>, range: &SliderRange) -> Option<CollisionOutcome> {
    let pressed_index = input.pressed_index;
    let start_value = input.active[pressed_index];
    let moving_forward = input.next_value > start_value;
    let moving_backward = input.next_value < start_value;
    let reaches_next = input
        .following
        .is_some_and(|value| input.next_value >= value - SWAP_EPSILON);
    let reaches_previous = input
        .previous
        .is_some_and(|value| input.next_value <= value + SWAP_EPSILON);
    let swaps_forward = moving_forward && reaches_next;
    let swaps_backward = moving_backward && reaches_previous;
    let swaps = swaps_forward || swaps_backward;
    if !swaps {
        return None;
    }
    let target_index = swap_target(pressed_index, swaps_forward);
    let initial_for_push: Vec<f64> = (0..input.candidates.len())
        .map(|index| initial_for_swap(&input, index))
        .collect();
    let target_value = input.candidates[target_index];
    let next_for_target = toward_target(input.next_value, target_value, swaps_forward);
    let mut adjusted = pushed_values(
        input.candidates,
        target_index,
        next_for_target,
        range,
        Some(&initial_for_push),
    );
    let neighbour_index = swap_neighbour(target_index, swaps_forward);
    let restored = restored_neighbour(&adjusted, neighbour_index, input.pressed_value, range);
    adjusted[neighbour_index] = fixed(restored, PUSHED_DIGITS.into());
    Some(CollisionOutcome {
        values: adjusted,
        thumb_index: target_index,
        did_swap: true,
    })
}

fn swap_target(pressed_index: usize, forward: bool) -> usize {
    if forward {
        return pressed_index + 1;
    }
    pressed_index - 1
}

fn swap_neighbour(target_index: usize, forward: bool) -> usize {
    if forward {
        return target_index - 1;
    }
    target_index + 1
}

fn initial_for_swap(input: &SwapInput<'_>, index: usize) -> f64 {
    let is_pressed = index == input.pressed_index;
    if is_pressed {
        return input.pressed_value;
    }
    let baseline = input.baseline.get(index).copied();
    baseline.unwrap_or(input.active[index])
}

fn toward_target(next_value: f64, target_value: f64, forward: bool) -> f64 {
    if forward {
        return next_value.max(target_value);
    }
    next_value.min(target_value)
}

fn restored_neighbour(
    adjusted: &[f64],
    index: usize,
    pressed_value: f64,
    range: &SliderRange,
) -> f64 {
    let gap = range.min_distance();
    let count = adjusted.len();
    let previous = neighbour_before(adjusted, index);
    let following = neighbour_after(adjusted, index);
    let from_previous = previous.map_or(range.min, |value| value + gap);
    let preceding = index as f64;
    let floor = range.min + preceding * gap;
    let lower = from_previous.max(floor);
    let from_following = following.map_or(range.max, |value| value - gap);
    let remaining = (count - 1 - index) as f64;
    let ceiling = range.max - remaining * gap;
    let upper = from_following.min(ceiling);
    clamp(pressed_value, lower, upper)
}

/// The `aria-valuetext` Base UI gives a thumb by default: for a range of two
/// thumbs, `8 start range` and `24 end range`; otherwise none.
pub fn default_value_text(values: &[f64], index: usize) -> Option<String> {
    formatted_value_text(values, index, None)
}

/// The `aria-valuetext` Base UI gives a thumb of a slider with `format`:
/// for a range of two thumbs, `8 GB start range` and `24 GB end range`;
/// for one thumb, its value in `format`, and none without a format.
pub fn formatted_value_text(
    values: &[f64],
    index: usize,
    format: Option<&NumberFormatOptions>,
) -> Option<String> {
    let value = values.get(index)?;
    let is_pair = values.len() == 2;
    if is_pair {
        let written = formatted_number(*value, format);
        let end = range_end_name(index);
        return Some(format!("{written} {end} range"));
    }
    let format = format?;
    let written = formatted_number(*value, Some(format));
    Some(written)
}

fn range_end_name(index: usize) -> &'static str {
    if index == 0 {
        return "start";
    }
    "end"
}

/// A value written as Base UI's `formatNumber` writes it without options:
/// `Intl.NumberFormat` for the default locale.
pub fn format_number(value: f64) -> String {
    formatted_number(value, None)
}

/// A value written as Base UI's `formatNumber` writes it with `format`, or
/// without options when there is none.
pub fn formatted_number(value: f64, format: Option<&NumberFormatOptions>) -> String {
    let options = format.copied().unwrap_or_default();
    let locale = NumberLocale::default();
    let formatted = NumberFormat::new(locale, &options);
    match formatted {
        Ok(format) => format.format(value),
        Err(_) => js_number(value),
    }
}

/// Which thumb draws on top: the active thumb, then in a range the one
/// used last, as Base UI's `SliderThumb` sets its `z-index`.
pub fn thumb_z_index(
    is_range: bool,
    index: usize,
    active: Option<usize>,
    last_used: Option<usize>,
) -> Option<u8> {
    let is_active = active == Some(index);
    if is_active {
        let top = if_range(is_range, 2, 1);
        return Some(top);
    }
    let was_last = last_used == Some(index);
    let lifts_last = is_range && was_last;
    if lifts_last {
        return Some(1);
    }
    None
}

fn if_range(is_range: bool, in_range: u8, alone: u8) -> u8 {
    if is_range {
        return in_range;
    }
    alone
}

/// The inline style of a thumb at `percent` along the track, as Base UI
/// writes it with the thumb centred on its value.
pub fn thumb_style(percent: f64, vertical: bool, rtl: bool, z_index: Option<u8>) -> String {
    let start_edge = start_edge_property(vertical);
    let cross_edge = cross_edge_property(vertical);
    let position = format!("{}%", js_number(percent));
    let along = translate_along(vertical, rtl);
    let across = translate_across(vertical);
    let mut style = format!(
        "position:absolute;{start_edge}:{position};{cross_edge}:50%;translate:{along}% {across}%"
    );
    if let Some(layer) = z_index {
        let declaration = format!(";z-index:{layer}");
        style.push_str(&declaration);
    }
    style
}

fn start_edge_property(vertical: bool) -> &'static str {
    if vertical {
        return "bottom";
    }
    "inset-inline-start"
}

fn cross_edge_property(vertical: bool) -> &'static str {
    if vertical {
        return "left";
    }
    "top"
}

fn translate_along(vertical: bool, rtl: bool) -> i8 {
    let backward = vertical || !rtl;
    if backward {
        return -50;
    }
    50
}

fn translate_across(vertical: bool) -> i8 {
    if vertical {
        return 50;
    }
    -50
}

/// The inline style of the indicator between `start` and `end` percent of
/// the track, as Base UI's `getIndicatorStyles` writes it: a single thumb
/// fills from the start, a range fills between its thumbs.
pub fn indicator_style(start: f64, end: f64, is_range: bool, vertical: bool) -> String {
    let position = indicator_position(vertical);
    let cross_size = cross_size_property(vertical);
    let start_edge = start_edge_property(vertical);
    let main_size = main_size_property(vertical);
    let start_text = format!("{}%", js_number(start));
    let size = end - start;
    let size_text = format!("{}%", js_number(size));
    if is_range {
        return format!(
            "position:{position};{cross_size}:inherit;{start_edge}:{start_text};{main_size}:{size_text}"
        );
    }
    format!("position:{position};{cross_size}:inherit;{start_edge}:0;{main_size}:{start_text}")
}

fn indicator_position(vertical: bool) -> &'static str {
    if vertical {
        return "absolute";
    }
    "relative"
}

fn cross_size_property(vertical: bool) -> &'static str {
    if vertical {
        return "width";
    }
    "height"
}

fn main_size_property(vertical: bool) -> &'static str {
    if vertical {
        return "height";
    }
    "width"
}

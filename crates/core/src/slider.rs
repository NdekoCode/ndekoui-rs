use crate::js::{js_number, js_to_fixed};
use crate::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};

const PUSHED_DIGITS: u8 = 12;

const SWAP_EPSILON: f64 = 1e-7;

pub const INTENTIONAL_DRAG_COUNT: u32 = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThumbCollision {
    #[default]
    Push,
    Swap,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SliderChangeReason {
    InputChange,
    TrackPress,
    Drag,
    Keyboard,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderRange {
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub large_step: f64,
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
    pub fn min_distance(&self) -> f64 {
        self.step * self.min_steps_between_values
    }
}

pub fn clamp(value: f64, min: f64, max: f64) -> f64 {
    let floored = value.max(min);
    floored.min(max)
}

pub fn shown_values(values: &[f64], range: &SliderRange) -> Vec<f64> {
    let mut shown: Vec<f64> = values
        .iter()
        .map(|value| clamp(*value, range.min, range.max))
        .collect();
    shown.sort_by(f64::total_cmp);
    shown
}

pub fn value_to_percent(value: f64, min: f64, max: f64) -> f64 {
    let span = max - min;
    let travelled = (value - min) * 100.0;
    travelled / span
}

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

pub fn round_value_to_step(value: f64, step: f64, min: f64) -> f64 {
    let steps = ((value - min) / step).round();
    let nearest = steps * step + min;
    let step_digits = decimal_precision(step);
    let min_digits = decimal_precision(min);
    let digits = step_digits.max(min_digits);
    fixed(nearest, digits)
}

fn fixed(value: f64, digits: usize) -> f64 {
    let capped = digits.min(100);
    let digits_u8 = u8::try_from(capped).unwrap_or(100);
    let written = js_to_fixed(value, digits_u8);
    written.parse().unwrap_or(value)
}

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

pub fn keeps_min_distance(values: &[f64], range: &SliderRange) -> bool {
    let min_distance = range.min_distance();
    values.windows(2).all(|pair| {
        let distance = (pair[0] - pair[1]).abs();
        distance >= min_distance
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SliderKey {
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    PageUp,
    PageDown,
    Home,
    End,
}

impl SliderKey {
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

    pub fn is_composite(self) -> bool {
        let is_page_up = self == Self::PageUp;
        let is_page_down = self == Self::PageDown;
        let is_page = is_page_up || is_page_down;
        !is_page
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyPress {
    pub key: SliderKey,
    pub shift: bool,
    pub rtl: bool,
}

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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ControlGeometry {
    pub left: f64,
    pub right: f64,
    pub bottom: f64,
    pub width: f64,
    pub height: f64,
    pub offset_start: f64,
    pub offset_end: f64,
    pub vertical: bool,
    pub rtl: bool,
}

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

#[derive(Clone, Debug, PartialEq)]
pub struct CollisionOutcome {
    pub values: Vec<f64>,
    pub thumb_index: usize,
    pub did_swap: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct CollisionInput<'a> {
    pub values: &'a [f64],
    pub current: Option<&'a [f64]>,
    pub initial: Option<&'a [f64]>,
    pub pressed_index: usize,
    pub next_value: f64,
}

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

pub fn default_value_text(values: &[f64], index: usize) -> Option<String> {
    formatted_value_text(values, index, None)
}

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

pub fn format_number(value: f64) -> String {
    formatted_number(value, None)
}

pub fn formatted_number(value: f64, format: Option<&NumberFormatOptions>) -> String {
    let options = format.copied().unwrap_or_default();
    let locale = NumberLocale::default();
    let formatted = NumberFormat::new(locale, &options);
    match formatted {
        Ok(format) => format.format(value),
        Err(_) => js_number(value),
    }
}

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

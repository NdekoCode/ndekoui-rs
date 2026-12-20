use super::geometry::{Rect, Sides, Size, overflow_of};
use super::options::{
    AlignAvoidance, FallbackAxisSide, Measures, PositionerOptions, SideAvoidance,
};
use super::output::{
    AdaptiveSides, ArrowPosition, DEFAULT_ADAPTIVE_SIDES, Position, PositionerVars,
};
use super::placement::{Align, Axis, PhysicalSide, Placement, Side};
use crate::js::{js_number, js_round};
use std::cmp::Ordering;

const MAX_RESET_COUNT: u32 = 50;
const FLIP_BIAS: f64 = 1.0;
const CORNER_ORIGIN_SHIFT: f64 = 1.0;

#[derive(Clone, Debug, PartialEq)]
pub enum RunStep {
    Apply(PositionerVars),
    Done(Position),
}

#[derive(Clone, Debug)]
pub struct PositionRun {
    options: PositionerOptions,
    measures: Measures,
    rects: Rects,
    chain: Vec<Middleware>,
    initial: Placement,
    placement: Placement,
    x: f64,
    y: f64,
    data: MiddlewareData,
    next: usize,
    resets: u32,
    vars: PositionerVars,
    transform_origin: String,
    applying: Option<Size>,
}

pub fn place(options: PositionerOptions, measures: Measures) -> Position {
    let mut run = PositionRun::new(options, measures);
    loop {
        let step = run.step();
        match step {
            RunStep::Apply(_) => run.resume(measures),
            RunStep::Done(position) => return position,
        }
    }
}

impl PositionRun {
    pub fn new(options: PositionerOptions, measures: Measures) -> Self {
        let side = options.side.physical(measures.rtl);
        let initial = Placement {
            side,
            align: options.align,
        };
        let rects = Rects::of(&measures);
        let chain = chain_of(&options);
        let (x, y) = coords_from_placement(&rects, initial, measures.rtl);
        Self {
            options,
            measures,
            rects,
            chain,
            initial,
            placement: initial,
            x,
            y,
            data: MiddlewareData::default(),
            next: 0,
            resets: 0,
            vars: PositionerVars::default(),
            transform_origin: String::new(),
            applying: None,
        }
    }

    pub fn step(&mut self) -> RunStep {
        loop {
            let is_applying = self.applying.is_some();
            if is_applying {
                return RunStep::Apply(self.vars);
            }
            let Some(middleware) = self.chain.get(self.next).copied() else {
                return RunStep::Done(self.position());
            };
            let is_size = middleware == Middleware::Size;
            if is_size {
                self.vars = self.size_vars();
                self.applying = Some(self.rects.floating);
                return RunStep::Apply(self.vars);
            }
            let outcome = self.run(middleware);
            self.settle(outcome);
        }
    }

    pub fn resume(&mut self, measures: Measures) {
        self.measures = measures;
        let Some(before) = self.applying.take() else {
            return;
        };
        let has_resized = before != measures.positioner;
        let outcome = resize_outcome(has_resized);
        self.settle(outcome);
    }

    fn run(&mut self, middleware: Middleware) -> Outcome {
        match middleware {
            Middleware::Offset => self.offset(),
            Middleware::Shift => self.shift(),
            Middleware::Flip => self.flip(),
            Middleware::Size => Outcome::none(),
            Middleware::Arrow => self.arrow(),
            Middleware::TransformOrigin => self.transform_origin(),
            Middleware::Hide => self.hide(),
            Middleware::AdaptiveOrigin => self.adaptive_origin(),
        }
    }

    fn settle(&mut self, outcome: Outcome) {
        if let Some(x) = outcome.x {
            self.x = x;
        }
        if let Some(y) = outcome.y {
            self.y = y;
        }
        let Some(reset) = outcome.reset else {
            self.next += 1;
            return;
        };
        let can_reset = self.resets < MAX_RESET_COUNT;
        if !can_reset {
            self.next += 1;
            return;
        }
        self.resets += 1;
        match reset {
            Reset::Again => {}
            Reset::Placement(placement) => {
                self.placement = placement;
                self.place_from_placement();
            }
            Reset::Rects => {
                self.rects = Rects::of(&self.measures);
                self.place_from_placement();
            }
        }
        self.next = 0;
    }

    fn place_from_placement(&mut self) {
        let (x, y) = coords_from_placement(&self.rects, self.placement, self.measures.rtl);
        self.x = x;
        self.y = y;
    }

    fn rtl(&self) -> bool {
        self.measures.rtl
    }

    fn floating_overflow(&self, padding: Sides) -> Sides {
        let rect = Rect {
            x: self.x,
            y: self.y,
            width: self.rects.floating.width,
            height: self.rects.floating.height,
        };
        overflow_of(rect, self.measures.boundary, padding, self.measures.frame)
    }

    fn has_arrow_alignment_offset(&self) -> bool {
        let offset = self.data.arrow.and_then(|arrow| arrow.alignment_offset);
        offset.is_some_and(is_truthy)
    }

    fn offset(&mut self) -> Outcome {
        let last_placement = self.data.offset.map(|data| data.placement);
        let is_same_placement = last_placement == Some(self.placement);
        let has_alignment_offset = self.has_arrow_alignment_offset();
        let skips = is_same_placement && has_alignment_offset;
        if skips {
            return Outcome::none();
        }
        let (dx, dy) = self.offset_coords();
        self.data.offset = Some(OffsetData {
            x: dx,
            y: dy,
            placement: self.placement,
        });
        let x = self.x + dx;
        let y = self.y + dy;
        Outcome::at(x, y)
    }

    fn offset_coords(&self) -> (f64, f64) {
        let placement = self.placement;
        let main_axis = self.options.side_offset;
        let is_vertical = placement.side_axis() == Axis::Y;
        let main_sign = away_sign(placement.side);
        let cross_sign = mirror_sign(self.rtl(), is_vertical);
        let cross_axis = aligned_offset(placement.align, self.options.align_offset);
        let main = main_axis * main_sign;
        let cross = cross_axis * cross_sign;
        if is_vertical {
            return (cross, main);
        }
        (main, cross)
    }

    fn cross_axis_shift_enabled(&self) -> bool {
        let avoidance = self.options.collision_avoidance;
        let is_disabled = is_shift_disabled(&self.options);
        let shifts_side = avoidance.side == SideAvoidance::Shift;
        let slides = self.options.sticky || self.options.shift_cross_axis || shifts_side;
        !is_disabled && slides
    }

    fn shift(&mut self) -> Outcome {
        let checks_main = self.options.collision_avoidance.align != AlignAvoidance::None;
        let checks_cross = self.cross_axis_shift_enabled();
        let overflow = self.floating_overflow(self.options.collision_padding);
        let cross_axis = self.placement.side_axis();
        let main_axis = cross_axis.opposite();
        let mut main = along(self.x, self.y, main_axis);
        let mut cross = along(self.x, self.y, cross_axis);
        if checks_main {
            main = clamp_into(main, overflow, main_axis);
        }
        if checks_cross {
            cross = clamp_into(cross, overflow, cross_axis);
        }
        let (mut x, mut y) = from_axes(main_axis, main, cross);
        let limits = !self.options.sticky && !self.options.shift_cross_axis;
        if limits {
            (x, y) = self.limit_shift(x, y);
        }
        let (enabled_x, enabled_y) = from_axes_bool(main_axis, checks_main, checks_cross);
        self.data.shift = Some(ShiftData {
            x: x - self.x,
            y: y - self.y,
            enabled_x,
            enabled_y,
        });
        Outcome::at(x, y)
    }

    fn limit_shift(&self, x: f64, y: f64) -> (f64, f64) {
        let placement = self.placement;
        let cross_axis = placement.side_axis();
        let main_axis = cross_axis.opposite();
        let reference = self.rects.reference;
        let floating = self.rects.floating;
        let offset = self.limit_offset();
        let main = along(x, y, main_axis);
        let main_start = reference.start(main_axis);
        let main_min = main_start - floating.length(main_axis) + offset;
        let main_max = main_start + reference.length(main_axis) - offset;
        let main = keep_within(main, main_min, main_max);
        let cross = along(x, y, cross_axis);
        let is_origin_side = placement.side.is_origin();
        let offset_data = self.data.offset.map_or(0.0, |data| data.along(cross_axis));
        let before = origin_part(is_origin_side, offset_data);
        let after = origin_part(!is_origin_side, offset_data);
        let cross_start = reference.start(cross_axis);
        let cross_min = cross_start - floating.length(cross_axis) + before;
        let cross_max = cross_start + reference.length(cross_axis) + after;
        let cross = keep_within(cross, cross_min, cross_max);
        from_axes(main_axis, main, cross)
    }

    fn limit_offset(&self) -> f64 {
        let Some(arrow) = self.measures.arrow else {
            return 0.0;
        };
        let padding = self.options.collision_padding;
        let is_vertical = self.placement.side_axis() == Axis::Y;
        let arrow_size = arrow.drawn.length(self.placement.alignment_axis());
        let amount = padding_across(padding, is_vertical);
        arrow_size / 2.0 + amount / 2.0
    }

    fn flip_padding(&self) -> Sides {
        let padding = self.options.collision_padding;
        let asked = self.options.side;
        let top = padding.top + FLIP_BIAS + bias_when(asked == Side::Bottom);
        let right = padding.right + FLIP_BIAS + bias_when(asked == Side::Left);
        let bottom = padding.bottom + FLIP_BIAS + bias_when(asked == Side::Top);
        let left = padding.left + FLIP_BIAS + bias_when(asked == Side::Right);
        Sides {
            top,
            right,
            bottom,
            left,
        }
    }

    fn flip(&mut self) -> Outcome {
        let has_alignment_offset = self.has_arrow_alignment_offset();
        if has_alignment_offset {
            return Outcome::none();
        }
        let avoidance = self.options.collision_avoidance;
        let checks_main = !self.options.shift_cross_axis && avoidance.side == SideAvoidance::Flip;
        let checks_alignment = avoidance.align == AlignAvoidance::Flip;
        let placement = self.placement;
        let initial = self.initial;
        let initial_axis = initial.side_axis();
        let placements = self.flip_placements();
        let overflow = self.floating_overflow(self.flip_padding());
        let mut overflows = Vec::new();
        if checks_main {
            overflows.push(overflow.of(placement.side));
        }
        if checks_alignment {
            let sides = alignment_sides(placement, &self.rects, self.rtl());
            overflows.push(overflow.of(sides[0]));
            overflows.push(overflow.of(sides[1]));
        }
        let mut tried = self.data.flip.overflows.clone();
        tried.push(PlacementOverflows {
            placement,
            overflows: overflows.clone(),
        });
        let fits = overflows.iter().all(|length| *length <= 0.0);
        if fits {
            return Outcome::none();
        }
        let next_index = self.data.flip.index + 1;
        if let Some(next) = placements.get(next_index).copied() {
            let ignores_alignment = checks_alignment && initial_axis != next.side_axis();
            let main_overflowed = tried
                .iter()
                .all(|entry| overflows_main(entry, initial_axis));
            let moves_on = !ignores_alignment || main_overflowed;
            if moves_on {
                self.data.flip = FlipData {
                    index: next_index,
                    overflows: tried,
                };
                return Outcome::reset(Reset::Placement(next));
            }
        }
        let fitting = first_fitting(&tried);
        let best = fitting.or_else(|| self.best_fit(&tried));
        let Some(best) = best else {
            return Outcome::none();
        };
        let changes = best != placement;
        if changes {
            return Outcome::reset(Reset::Placement(best));
        }
        Outcome::none()
    }

    fn flip_placements(&self) -> Vec<Placement> {
        let initial = self.initial;
        let mut placements = vec![initial];
        let is_base = !initial.is_aligned();
        if is_base {
            placements.push(initial.opposite());
        } else {
            placements.extend(initial.expanded());
        }
        let direction = self.options.collision_avoidance.fallback_axis_side;
        let from_start = direction == FallbackAxisSide::Start;
        let goes_across = direction != FallbackAxisSide::None;
        if goes_across {
            let across = initial.across(from_start, self.rtl());
            placements.extend(across);
        }
        placements
    }

    fn best_fit(&self, tried: &[PlacementOverflows]) -> Option<Placement> {
        let direction = self.options.collision_avoidance.fallback_axis_side;
        let goes_across = direction != FallbackAxisSide::None;
        let initial_axis = self.initial.side_axis();
        let candidates = tried.iter().filter(|entry| {
            let axis = entry.placement.side_axis();
            let is_kept = axis == initial_axis || axis == Axis::Y;
            !goes_across || is_kept
        });
        let best = candidates.min_by(|a, b| {
            let a_total = total_overflow(a);
            let b_total = total_overflow(b);
            compare_lengths(a_total, b_total)
        });
        best.map(|entry| entry.placement)
    }

    fn size_vars(&self) -> PositionerVars {
        let overflow = self.floating_overflow(self.options.collision_padding);
        let placement = self.placement;
        let is_vertical = placement.side_axis() == Axis::Y;
        let floating = self.rects.floating;
        let (height_side, width_side) = grow_sides(placement, self.rtl());
        let max_height = floating.height - overflow.top - overflow.bottom;
        let max_width = floating.width - overflow.left - overflow.right;
        let side_height = floating.height - overflow.of(height_side);
        let side_width = floating.width - overflow.of(width_side);
        let mut available_height = side_height.min(max_height);
        let mut available_width = side_width.min(max_width);
        if let Some(shift) = self.data.shift {
            if shift.enabled_x {
                available_width = max_width;
            }
            if shift.enabled_y {
                available_height = max_height;
            }
        }
        let has_shift = self.data.shift.is_some();
        let is_centered = !placement.is_aligned();
        let is_free = !has_shift && is_centered;
        if is_free && is_vertical {
            let widest = overflow.left.max(overflow.right);
            available_width = floating.width - 2.0 * widest;
        }
        if is_free && !is_vertical {
            let tallest = overflow.top.max(overflow.bottom);
            available_height = floating.height - 2.0 * tallest;
        }
        let ratio = self.measures.device_pixel_ratio;
        let reference = self.rects.reference;
        let anchor_width = snapped_length(reference.x, reference.width, ratio);
        let anchor_height = snapped_length(reference.y, reference.height, ratio);
        PositionerVars {
            available_width,
            available_height,
            anchor_width,
            anchor_height,
        }
    }

    fn arrow(&mut self) -> Outcome {
        let (arrow_size, padding) = self.arrow_size_and_padding();
        let placement = self.placement;
        let axis = placement.alignment_axis();
        let reference = self.rects.reference;
        let floating = self.rects.floating;
        let coord = along(self.x, self.y, axis);
        let arrow_length = arrow_size.length(axis);
        let reference_length = reference.length(axis);
        let floating_length = floating.length(axis);
        let end_diff = reference_length + reference.start(axis) - coord - floating_length;
        let start_diff = coord - reference.start(axis);
        let client_length = self.measures.positioner_client.length(axis);
        let client_size = or_when_falsy(client_length, floating_length);
        let center_to_reference = end_diff / 2.0 - start_diff / 2.0;
        let largest_padding = client_size / 2.0 - arrow_length / 2.0 - 1.0;
        let min_padding = padding.min(largest_padding);
        let max_padding = padding.min(largest_padding);
        let min = min_padding;
        let max = client_size - arrow_length - max_padding;
        let center = client_size / 2.0 - arrow_length / 2.0 + center_to_reference;
        let offset = clamp(min, center, max);
        let is_first = self.data.arrow.is_none();
        let is_off_center = center != offset;
        let is_below_min = center < min;
        let edge_padding = pick(is_below_min, min_padding, max_padding);
        let room = reference_length / 2.0 - edge_padding - arrow_length / 2.0;
        let is_too_small = room < 0.0;
        let adds_offset = is_first && placement.is_aligned() && is_off_center && is_too_small;
        let alignment_offset = alignment_offset_of(adds_offset, is_below_min, center, min, max);
        let center_offset = center - offset - alignment_offset;
        let mut data = self.data.arrow.unwrap_or_default();
        match axis {
            Axis::X => data.x = Some(offset),
            Axis::Y => data.y = Some(offset),
        }
        data.center_offset = center_offset;
        if adds_offset {
            data.alignment_offset = Some(alignment_offset);
        }
        self.data.arrow = Some(data);
        let moved = coord + alignment_offset;
        let (x, y) = with_axis(self.x, self.y, axis, moved);
        let mut outcome = Outcome::at(x, y);
        if adds_offset {
            outcome.reset = Some(Reset::Again);
        }
        outcome
    }

    fn arrow_size_and_padding(&self) -> (Size, f64) {
        let Some(arrow) = self.measures.arrow else {
            return (Size::default(), 0.0);
        };
        (arrow.size, self.options.arrow_padding)
    }

    fn transform_origin(&mut self) -> Outcome {
        let placement = self.placement;
        let is_vertical = placement.side_axis() == Axis::Y;
        let cross = self.cross_origin(is_vertical);
        let side = self.side_origin(is_vertical);
        self.transform_origin = origin_of(is_vertical, &cross, &side);
        Outcome::none()
    }

    fn cross_origin(&self, is_vertical: bool) -> String {
        let placement = self.placement;
        let has_arrow = self.measures.arrow.is_some();
        let shift = self.data.shift.unwrap_or_default();
        let shift_across = pick(is_vertical, shift.x, shift.y);
        let shift_across = or_when_falsy(shift_across, 0.0);
        let barely_shifted = shift_across.abs() <= CORNER_ORIGIN_SHIFT;
        let on_corner = !has_arrow && placement.is_aligned() && barely_shifted;
        if on_corner {
            let is_start = placement.align == Align::Start;
            let is_mirrored = is_vertical && self.rtl();
            let is_far = is_start == is_mirrored;
            return corner_origin(is_far).to_string();
        }
        let arrow = self.data.arrow.unwrap_or_default();
        let arrow_offset = pick(is_vertical, arrow.x, arrow.y);
        let arrow_offset = or_when_falsy(arrow_offset.unwrap_or(0.0), 0.0);
        let client = self.measures.arrow.map(|arrow| arrow.client);
        let arrow_length = client.map_or(0.0, |size| pick(is_vertical, size.width, size.height));
        let arrow_length = or_when_falsy(arrow_length, 0.0);
        let point = arrow_offset + arrow_length / 2.0;
        let number = js_number(point);
        format!("{number}px")
    }

    fn side_origin(&self, is_vertical: bool) -> String {
        let side_offset = self.options.side_offset;
        let shift = self.data.shift.unwrap_or_default();
        let shift_down = or_when_falsy(shift.y, 0.0);
        let slid_far = shift_down.abs() > side_offset;
        let follows_anchor = self.cross_axis_shift_enabled() && is_vertical && slid_far;
        if follows_anchor {
            let reference = self.rects.reference;
            let middle = reference.y + reference.height / 2.0 - self.y;
            let number = js_number(middle);
            return format!("{number}px");
        }
        let faces_origin = self.placement.side.is_origin();
        if faces_origin {
            let number = js_number(side_offset);
            return format!("calc(100% + {number}px)");
        }
        let number = js_number(-side_offset);
        format!("{number}px")
    }

    fn hide(&mut self) -> Outcome {
        let reference = self.rects.reference;
        let has_no_box = reference == Rect::default();
        let overflow = overflow_of(
            reference,
            self.measures.anchor_boundary,
            Sides::default(),
            self.measures.frame,
        );
        let gone_up = overflow.top - reference.height >= 0.0;
        let gone_right = overflow.right - reference.width >= 0.0;
        let gone_down = overflow.bottom - reference.height >= 0.0;
        let gone_left = overflow.left - reference.width >= 0.0;
        let is_out = gone_up || gone_right || gone_down || gone_left;
        self.data.anchor_hidden = is_out || has_no_box;
        Outcome::none()
    }

    fn adaptive_origin(&mut self) -> Outcome {
        if !self.measures.has_transition {
            self.data.adaptive = Some(DEFAULT_ADAPTIVE_SIDES);
            return Outcome::at(self.x, self.y);
        }
        let container = self.measures.container;
        let floating = self.rects.floating;
        let side = self.placement.side;
        let mut x = self.x;
        let mut y = self.y;
        let mut sides = DEFAULT_ADAPTIVE_SIDES;
        if side == PhysicalSide::Left {
            x = container.width - (self.x + floating.width);
            sides.horizontal = PhysicalSide::Right;
        }
        if side == PhysicalSide::Top {
            y = container.height - (self.y + floating.height);
            sides.vertical = PhysicalSide::Bottom;
        }
        self.data.adaptive = Some(sides);
        Outcome::at(x, y)
    }

    fn position(&self) -> Position {
        let rtl = self.rtl();
        let side = Side::of_drawn(self.options.side, self.placement.side, rtl);
        let arrow = self.data.arrow.unwrap_or_default();
        let arrow = ArrowPosition {
            x: arrow.x,
            y: arrow.y,
            center_offset: arrow.center_offset,
        };
        Position {
            x: self.x,
            y: self.y,
            placement: self.placement,
            side,
            align: self.placement.align,
            vars: self.vars,
            transform_origin: self.transform_origin.clone(),
            arrow,
            anchor_hidden: self.data.anchor_hidden,
            adaptive: self.data.adaptive,
            device_pixel_ratio: self.measures.device_pixel_ratio,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Middleware {
    Offset,
    Shift,
    Flip,
    Size,
    Arrow,
    TransformOrigin,
    Hide,
    AdaptiveOrigin,
}

fn chain_of(options: &PositionerOptions) -> Vec<Middleware> {
    let avoidance = options.collision_avoidance;
    let flips = avoidance.side != SideAvoidance::None;
    let shifts = !is_shift_disabled(options);
    let shifts_side = avoidance.side == SideAvoidance::Shift;
    let shifts_align = avoidance.align == AlignAvoidance::Shift;
    let is_centered = options.align == Align::Center;
    let shift_first = shifts_side || shifts_align || is_centered;
    let mut chain = vec![Middleware::Offset];
    if shift_first {
        push_when(&mut chain, shifts, Middleware::Shift);
        push_when(&mut chain, flips, Middleware::Flip);
    } else {
        push_when(&mut chain, flips, Middleware::Flip);
        push_when(&mut chain, shifts, Middleware::Shift);
    }
    chain.push(Middleware::Size);
    chain.push(Middleware::Arrow);
    chain.push(Middleware::TransformOrigin);
    chain.push(Middleware::Hide);
    push_when(
        &mut chain,
        options.adaptive_origin,
        Middleware::AdaptiveOrigin,
    );
    chain
}

fn push_when(chain: &mut Vec<Middleware>, is_on: bool, middleware: Middleware) {
    if is_on {
        chain.push(middleware);
    }
}

fn is_shift_disabled(options: &PositionerOptions) -> bool {
    let avoidance = options.collision_avoidance;
    let keeps_align = avoidance.align == AlignAvoidance::None;
    let shifts_side = avoidance.side == SideAvoidance::Shift;
    keeps_align && !shifts_side
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Rects {
    reference: Rect,
    floating: Size,
}

impl Rects {
    fn of(measures: &Measures) -> Self {
        Self {
            reference: measures.anchor,
            floating: measures.positioner,
        }
    }
}

#[derive(Clone, Debug, Default)]
struct MiddlewareData {
    offset: Option<OffsetData>,
    flip: FlipData,
    shift: Option<ShiftData>,
    arrow: Option<ArrowData>,
    anchor_hidden: bool,
    adaptive: Option<AdaptiveSides>,
}

#[derive(Clone, Copy, Debug)]
struct OffsetData {
    x: f64,
    y: f64,
    placement: Placement,
}

impl OffsetData {
    fn along(self, axis: Axis) -> f64 {
        along(self.x, self.y, axis)
    }
}

#[derive(Clone, Debug, Default)]
struct FlipData {
    index: usize,
    overflows: Vec<PlacementOverflows>,
}

#[derive(Clone, Debug)]
struct PlacementOverflows {
    placement: Placement,
    overflows: Vec<f64>,
}

#[derive(Clone, Copy, Debug, Default)]
struct ShiftData {
    x: f64,
    y: f64,
    enabled_x: bool,
    enabled_y: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct ArrowData {
    x: Option<f64>,
    y: Option<f64>,
    center_offset: f64,
    alignment_offset: Option<f64>,
}

#[derive(Clone, Copy, Debug)]
struct Outcome {
    x: Option<f64>,
    y: Option<f64>,
    reset: Option<Reset>,
}

impl Outcome {
    fn none() -> Self {
        Self {
            x: None,
            y: None,
            reset: None,
        }
    }

    fn at(x: f64, y: f64) -> Self {
        Self {
            x: Some(x),
            y: Some(y),
            reset: None,
        }
    }

    fn reset(reset: Reset) -> Self {
        Self {
            x: None,
            y: None,
            reset: Some(reset),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Reset {
    Again,
    Placement(Placement),
    Rects,
}

fn resize_outcome(has_resized: bool) -> Outcome {
    if has_resized {
        return Outcome::reset(Reset::Rects);
    }
    Outcome::none()
}

fn coords_from_placement(rects: &Rects, placement: Placement, rtl: bool) -> (f64, f64) {
    let reference = rects.reference;
    let floating = rects.floating;
    let common_x = reference.x + reference.width / 2.0 - floating.width / 2.0;
    let common_y = reference.y + reference.height / 2.0 - floating.height / 2.0;
    let (x, y) = match placement.side {
        PhysicalSide::Top => (common_x, reference.y - floating.height),
        PhysicalSide::Bottom => (common_x, reference.y + reference.height),
        PhysicalSide::Right => (reference.x + reference.width, common_y),
        PhysicalSide::Left => (reference.x - floating.width, common_y),
    };
    if !placement.is_aligned() {
        return (x, y);
    }
    let axis = placement.alignment_axis();
    let is_vertical = placement.side_axis() == Axis::Y;
    let common_align = reference.length(axis) / 2.0 - floating.length(axis) / 2.0;
    let direction = end_sign(placement.align);
    let mirror = mirror_sign(rtl, is_vertical);
    let shift = common_align * direction * mirror;
    let moved = along(x, y, axis) + shift;
    with_axis(x, y, axis, moved)
}

fn alignment_sides(placement: Placement, rects: &Rects, rtl: bool) -> [PhysicalSide; 2] {
    let axis = placement.alignment_axis();
    let mut main = main_alignment_side(placement, axis, rtl);
    let reference_length = rects.reference.length(axis);
    let floating_length = rects.floating.length(axis);
    let is_anchor_longer = reference_length > floating_length;
    if is_anchor_longer {
        main = main.opposite();
    }
    [main, main.opposite()]
}

fn main_alignment_side(placement: Placement, axis: Axis, rtl: bool) -> PhysicalSide {
    let align = placement.align;
    if axis == Axis::Y {
        let is_start = align == Align::Start;
        if is_start {
            return PhysicalSide::Bottom;
        }
        return PhysicalSide::Top;
    }
    let line_start = start_alignment(rtl);
    let is_line_start = align == line_start;
    if is_line_start {
        return PhysicalSide::Right;
    }
    PhysicalSide::Left
}

fn start_alignment(rtl: bool) -> Align {
    if rtl {
        return Align::End;
    }
    Align::Start
}

fn grow_sides(placement: Placement, rtl: bool) -> (PhysicalSide, PhysicalSide) {
    let side = placement.side;
    let align = placement.align;
    let is_vertical = placement.side_axis() == Axis::Y;
    if is_vertical {
        let line_end = start_alignment(rtl).opposite();
        let grows_left = align == line_end;
        let width_side = pick_side(grows_left, PhysicalSide::Left, PhysicalSide::Right);
        return (side, width_side);
    }
    let grows_up = align == Align::End;
    let height_side = pick_side(grows_up, PhysicalSide::Top, PhysicalSide::Bottom);
    (height_side, side)
}

fn pick_side(condition: bool, when_true: PhysicalSide, when_false: PhysicalSide) -> PhysicalSide {
    if condition {
        return when_true;
    }
    when_false
}

fn pick<T>(condition: bool, when_true: T, when_false: T) -> T {
    if condition {
        return when_true;
    }
    when_false
}

fn along(x: f64, y: f64, axis: Axis) -> f64 {
    match axis {
        Axis::X => x,
        Axis::Y => y,
    }
}

fn with_axis(x: f64, y: f64, axis: Axis, value: f64) -> (f64, f64) {
    match axis {
        Axis::X => (value, y),
        Axis::Y => (x, value),
    }
}

fn from_axes(main_axis: Axis, main: f64, cross: f64) -> (f64, f64) {
    match main_axis {
        Axis::X => (main, cross),
        Axis::Y => (cross, main),
    }
}

fn from_axes_bool(main_axis: Axis, main: bool, cross: bool) -> (bool, bool) {
    match main_axis {
        Axis::X => (main, cross),
        Axis::Y => (cross, main),
    }
}

fn clamp(start: f64, value: f64, end: f64) -> f64 {
    let capped = value.min(end);
    start.max(capped)
}

fn clamp_into(coord: f64, overflow: Sides, axis: Axis) -> f64 {
    let start = coord + overflow.start_of(axis);
    let end = coord - overflow.end_of(axis);
    clamp(start, coord, end)
}

fn keep_within(value: f64, min: f64, max: f64) -> f64 {
    let is_below = value < min;
    if is_below {
        return min;
    }
    let is_above = value > max;
    if is_above {
        return max;
    }
    value
}

fn origin_part(applies: bool, value: f64) -> f64 {
    if applies {
        return value;
    }
    0.0
}

fn padding_across(padding: Sides, is_vertical: bool) -> f64 {
    if is_vertical {
        return padding.left + padding.right;
    }
    padding.top + padding.bottom
}

fn bias_when(applies: bool) -> f64 {
    if applies {
        return FLIP_BIAS;
    }
    0.0
}

fn away_sign(side: PhysicalSide) -> f64 {
    if side.is_origin() {
        return -1.0;
    }
    1.0
}

fn mirror_sign(rtl: bool, is_vertical: bool) -> f64 {
    let mirrors = rtl && is_vertical;
    if mirrors {
        return -1.0;
    }
    1.0
}

fn end_sign(align: Align) -> f64 {
    if align == Align::End {
        return 1.0;
    }
    -1.0
}

fn aligned_offset(align: Align, align_offset: f64) -> f64 {
    if align == Align::End {
        return -align_offset;
    }
    align_offset
}

fn or_when_falsy(value: f64, fallback: f64) -> f64 {
    let is_truthy = is_truthy(value);
    if is_truthy {
        return value;
    }
    fallback
}

fn is_truthy(value: f64) -> bool {
    let is_zero = value == 0.0;
    let is_nan = value.is_nan();
    !is_zero && !is_nan
}

fn snapped_length(start: f64, length: f64, ratio: f64) -> f64 {
    let end = js_round((start + length) * ratio);
    let begin = js_round(start * ratio);
    (end - begin) / ratio
}

fn origin_of(is_vertical: bool, cross: &str, side: &str) -> String {
    if is_vertical {
        return format!("{cross} {side}");
    }
    format!("{side} {cross}")
}

fn corner_origin(is_far: bool) -> &'static str {
    if is_far {
        return "100%";
    }
    "0%"
}

fn alignment_offset_of(adds: bool, is_below_min: bool, center: f64, min: f64, max: f64) -> f64 {
    if !adds {
        return 0.0;
    }
    if is_below_min {
        return center - min;
    }
    center - max
}

fn overflows_main(entry: &PlacementOverflows, initial_axis: Axis) -> bool {
    let is_same_axis = entry.placement.side_axis() == initial_axis;
    if !is_same_axis {
        return true;
    }
    let first = entry.overflows.first().copied();
    first.is_some_and(|length| length > 0.0)
}

fn first_fitting(tried: &[PlacementOverflows]) -> Option<Placement> {
    let fitting = tried.iter().filter(|entry| fits_main(entry));
    let best = fitting.min_by(|a, b| {
        let a_key = second_overflow(a);
        let b_key = second_overflow(b);
        compare_lengths(a_key, b_key)
    });
    best.map(|entry| entry.placement)
}

fn fits_main(entry: &PlacementOverflows) -> bool {
    let first = entry.overflows.first().copied();
    first.is_some_and(|length| length <= 0.0)
}

fn second_overflow(entry: &PlacementOverflows) -> f64 {
    let second = entry.overflows.get(1).copied();
    let second = second.unwrap_or(0.0);
    or_when_nan(second)
}

fn or_when_nan(value: f64) -> f64 {
    if value.is_nan() {
        return 0.0;
    }
    value
}

fn compare_lengths(a: f64, b: f64) -> Ordering {
    let order = a.partial_cmp(&b);
    order.unwrap_or(Ordering::Equal)
}

fn total_overflow(entry: &PlacementOverflows) -> f64 {
    let spilled = entry.overflows.iter().filter(|length| **length > 0.0);
    spilled.sum()
}

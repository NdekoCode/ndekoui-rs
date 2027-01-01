use std::f64::consts::PI;

use gpui::{
    Bounds, LineCap, LineJoin, PathBuilder, PathStyle, Pixels, StrokeOptions, StyledText,
    TextAlign, TextLayout, canvas, point, size,
};
use ndekoui_gpui::motion::{Carry, CubicBezier, InViewOptions, use_in_view_within};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

#[allow(dead_code, reason = "an app uses only some of the actions")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HighlighterAction {
    #[default]
    Highlight,
    Underline,
    Box,
    Circle,
    Strike,
}

#[allow(dead_code, reason = "an app uses only some of the tones")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HighlighterTone {
    Primary,
    Success,
    Warning,
    Info,
    Destructive,
}

impl HighlighterAction {
    fn default_tone(self) -> HighlighterTone {
        if self == Self::Highlight {
            return HighlighterTone::Warning;
        }
        HighlighterTone::Primary
    }

    fn default_padding(self) -> f64 {
        match self {
            Self::Highlight | Self::Underline | Self::Strike => 2.0,
            Self::Box => 5.0,
            Self::Circle => 8.0,
        }
    }

    fn default_passes(self) -> u32 {
        if self == Self::Highlight {
            return 1;
        }
        2
    }

    fn name(self) -> &'static str {
        match self {
            Self::Highlight => "highlight",
            Self::Underline => "underline",
            Self::Box => "box",
            Self::Circle => "circle",
            Self::Strike => "strike",
        }
    }

    fn line_cap(self) -> LineCap {
        if self == Self::Highlight {
            return LineCap::Butt;
        }
        LineCap::Round
    }

    fn color(self, tone: HighlighterTone) -> Hsla {
        if self == Self::Highlight {
            return tone.band_color().opacity(BAND_OPACITY);
        }
        tone.line_color()
    }
}

impl HighlighterTone {
    fn band_color(self) -> Hsla {
        match self {
            Self::Primary => theme().primary,
            Self::Success => theme().success,
            Self::Warning => theme().warning,
            Self::Info => theme().info,
            Self::Destructive => theme().destructive,
        }
    }

    fn line_color(self) -> Hsla {
        match self {
            Self::Primary => theme().primary,
            Self::Success => theme().success_foreground,
            Self::Warning => theme().warning_foreground,
            Self::Info => theme().info_foreground,
            Self::Destructive => theme().destructive_ink,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct LineBox {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// A stroke of the pen, as the points it goes through.
#[derive(Clone, Debug, PartialEq)]
struct Stroke {
    points: Vec<Point>,
    width: f64,
    delay: f64,
    duration: f64,
}

struct StrokeShape {
    points: Vec<Point>,
    width: f64,
}

#[derive(Clone, Copy)]
struct DrawSlot {
    start: f64,
    length: f64,
}

#[derive(Clone, Copy)]
struct PenOptions {
    action: HighlighterAction,
    seed: u32,
    padding: f64,
    stroke_width: f64,
    pass_count: u32,
    duration: f64,
    delay: f64,
}

const MODULUS: u64 = 2_147_483_647;

const LAST_STATE: u64 = MODULUS - 1;

const MULTIPLIER: u64 = 16_807;

const HASH_START: u32 = 2_166_136_261;

const HASH_PRIME: u32 = 16_777_619;

const DEFAULT_STROKE_WIDTH: f64 = 2.0;

const DEFAULT_DURATION: f64 = 0.8;

const FIRST_PASS_SHARE: f64 = 0.7;

const SECOND_PASS_OFFSET: f64 = 0.3;

const BAND_OPACITY: f32 = 0.35;

const BAND_THICKNESS: f64 = 0.8;

const BAND_CENTRE: f64 = 0.55;

const STRIKE_LINE: f64 = 0.52;

const CIRCLE_STEPS: u32 = 16;

const START_ANGLE: f64 = PI * -0.62;

const FULL_TURN_AND_OVERLAP: f64 = PI * 2.15;

const CURVE_STEPS: u32 = 16;

const DRAWING: CubicBezier = CubicBezier::new(0.65, 0.0, 0.35, 1.0);

const FADING: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const FADE_IN: f64 = 0.2;

const ERASE: f64 = 0.15;

const MS_PER_SECOND: f64 = 1000.0;

const VIEW_MARGIN: &str = "0px 0px -10% 0px";

fn seed_of(text: &str) -> u32 {
    let mut hash = HASH_START;
    for character in text.chars() {
        hash ^= u32::from(character);
        hash = hash.wrapping_mul(HASH_PRIME);
    }
    hash
}

struct Random {
    state: u64,
}

impl Random {
    fn new(seed: u32) -> Self {
        let state = u64::from(seed) % MODULUS;
        if state == 0 {
            return Self { state: LAST_STATE };
        }
        Self { state }
    }

    fn next(&mut self) -> f64 {
        let product = self.state * MULTIPLIER;
        self.state = product % MODULUS;
        let offset = self.state - 1;
        offset as f64 / LAST_STATE as f64
    }

    fn jitter(&mut self, amount: f64) -> f64 {
        let doubled = self.next() * 2.0;
        let centred = doubled - 1.0;
        centred * amount
    }

    fn nudge(&mut self, point: Point, amount: f64) -> Point {
        let offset_x = self.jitter(amount);
        let offset_y = self.jitter(amount);
        Point {
            x: point.x + offset_x,
            y: point.y + offset_y,
        }
    }
}

/// Adds the points of a curve to a stroke that already stands at its start.
fn add_curve(points: &mut Vec<Point>, first: Point, second: Point, end: Point) {
    let Some(start) = points.last().copied() else {
        return;
    };
    for step in 1..=CURVE_STEPS {
        let share = f64::from(step) / f64::from(CURVE_STEPS);
        let rest = 1.0 - share;
        let from_start = rest * rest * rest;
        let from_first = 3.0 * rest * rest * share;
        let from_second = 3.0 * rest * share * share;
        let from_end = share * share * share;
        let along = |start: f64, first: f64, second: f64, end: f64| {
            start * from_start + first * from_first + second * from_second + end * from_end
        };
        points.push(Point {
            x: along(start.x, first.x, second.x, end.x),
            y: along(start.y, first.y, second.y, end.y),
        });
    }
}

fn two_thirds_toward(from: Point, to: Point) -> Point {
    Point {
        x: from.x + (to.x - from.x) * 2.0 / 3.0,
        y: from.y + (to.y - from.y) * 2.0 / 3.0,
    }
}

fn horizontal_stroke_of(
    left: f64,
    right: f64,
    y: f64,
    random: &mut Random,
    wobble: f64,
) -> Vec<Point> {
    let start = random.nudge(Point { x: left, y }, wobble);
    let end = random.nudge(Point { x: right, y }, wobble);
    let third = (end.x - start.x) / 3.0;
    let first_lift = random.jitter(wobble);
    let second_lift = random.jitter(wobble);
    let first = Point {
        x: start.x + third,
        y: y + first_lift,
    };
    let second = Point {
        x: end.x - third,
        y: y + second_lift,
    };
    let mut points = vec![start];
    add_curve(&mut points, first, second, end);
    points
}

fn add_bowed_side(points: &mut Vec<Point>, from: Point, to: Point, random: &mut Random) {
    let middle = Point {
        x: (from.x + to.x) / 2.0,
        y: (from.y + to.y) / 2.0,
    };
    let control = random.nudge(middle, 1.5);
    let first = two_thirds_toward(from, control);
    let second = two_thirds_toward(to, control);
    add_curve(points, first, second, to);
}

fn box_stroke_of(line: LineBox, padding: f64, random: &mut Random) -> Vec<Point> {
    let left = line.x - padding;
    let top = line.y - padding;
    let right = line.x + line.width + padding;
    let bottom = line.y + line.height + padding;
    let top_left = random.nudge(Point { x: left, y: top }, 1.5);
    let top_right = random.nudge(Point { x: right, y: top }, 1.5);
    let bottom_right = random.nudge(
        Point {
            x: right,
            y: bottom,
        },
        1.5,
    );
    let bottom_left = random.nudge(Point { x: left, y: bottom }, 1.5);
    let overshoot = Point {
        x: left,
        y: top - 3.0,
    };
    let closing = random.nudge(overshoot, 1.5);
    let mut points = vec![top_left];
    add_bowed_side(&mut points, top_left, top_right, random);
    add_bowed_side(&mut points, top_right, bottom_right, random);
    add_bowed_side(&mut points, bottom_right, bottom_left, random);
    add_bowed_side(&mut points, bottom_left, closing, random);
    points
}

fn control_after_of(previous: Point, current: Point, next: Point) -> Point {
    let step_x = (next.x - previous.x) / 6.0;
    let step_y = (next.y - previous.y) / 6.0;
    Point {
        x: current.x + step_x,
        y: current.y + step_y,
    }
}

fn control_before_of(current: Point, next: Point, after: Point) -> Point {
    let step_x = (after.x - current.x) / 6.0;
    let step_y = (after.y - current.y) / 6.0;
    Point {
        x: next.x - step_x,
        y: next.y - step_y,
    }
}

fn smooth_stroke_of(corners: &[Point]) -> Vec<Point> {
    let mut points: Vec<Point> = corners.first().copied().into_iter().collect();
    for (index, pair) in corners.windows(2).enumerate() {
        let current = pair[0];
        let next = pair[1];
        let previous_index = index.saturating_sub(1);
        let previous = corners[previous_index];
        let after = corners.get(index + 2).copied().unwrap_or(next);
        let first_control = control_after_of(previous, current, next);
        let second_control = control_before_of(current, next, after);
        add_curve(&mut points, first_control, second_control, next);
    }
    points
}

fn circle_stroke_of(line: LineBox, padding: f64, random: &mut Random) -> Vec<Point> {
    let half_width = line.width / 2.0;
    let half_height = line.height / 2.0;
    let middle = Point {
        x: line.x + half_width,
        y: line.y + half_height,
    };
    let centre = random.nudge(middle, 1.0);
    let radius_x = half_width * 1.08 + padding;
    let radius_y = half_height + padding;
    let start_angle = START_ANGLE + random.jitter(0.15);
    let sweep = FULL_TURN_AND_OVERLAP + random.jitter(0.1);
    let mut points = Vec::new();
    for step in 0..=CIRCLE_STEPS {
        let progress = f64::from(step) / f64::from(CIRCLE_STEPS);
        let angle = start_angle + sweep * progress;
        let drift = progress * 0.07;
        let wobble = random.jitter(0.035);
        let scale = 1.0 + drift + wobble;
        let offset_x = angle.cos() * radius_x * scale;
        let offset_y = angle.sin() * radius_y * scale;
        points.push(Point {
            x: centre.x + offset_x,
            y: centre.y + offset_y,
        });
    }
    smooth_stroke_of(&points)
}

fn shape_of(options: &PenOptions, line: LineBox, random: &mut Random) -> StrokeShape {
    let padding = options.padding;
    let width = options.stroke_width;
    let left = line.x - padding;
    let right = line.x + line.width + padding;
    match options.action {
        HighlighterAction::Highlight => {
            let centre = line.y + line.height * BAND_CENTRE;
            let points = horizontal_stroke_of(left, right, centre, random, 1.0);
            let thickness = line.height * BAND_THICKNESS;
            StrokeShape {
                points,
                width: thickness,
            }
        }
        HighlighterAction::Underline => {
            let bottom = line.y + line.height + padding;
            let points = horizontal_stroke_of(left, right, bottom, random, 1.5);
            StrokeShape { points, width }
        }
        HighlighterAction::Strike => {
            let middle = line.y + line.height * STRIKE_LINE;
            let points = horizontal_stroke_of(left, right, middle, random, 1.2);
            StrokeShape { points, width }
        }
        HighlighterAction::Box => {
            let points = box_stroke_of(line, padding, random);
            StrokeShape { points, width }
        }
        HighlighterAction::Circle => {
            let points = circle_stroke_of(line, padding, random);
            StrokeShape { points, width }
        }
    }
}

fn slots_of(lines: &[LineBox], duration: f64, delay: f64) -> Vec<DrawSlot> {
    let total_width: f64 = lines.iter().map(|line| line.width).sum();
    let mut slots = Vec::new();
    let mut start = delay;
    for line in lines {
        let share = line.width / total_width;
        let length = duration * share;
        slots.push(DrawSlot { start, length });
        start += length;
    }
    slots
}

fn pass_timing_of(slot: DrawSlot, pass: u32, pass_count: u32) -> DrawSlot {
    if pass_count == 1 {
        return slot;
    }
    let offset = slot.length * SECOND_PASS_OFFSET * f64::from(pass);
    DrawSlot {
        start: slot.start + offset,
        length: slot.length * FIRST_PASS_SHARE,
    }
}

fn strokes_of(lines: &[LineBox], options: &PenOptions) -> Vec<Stroke> {
    let mut random = Random::new(options.seed);
    let slots = slots_of(lines, options.duration, options.delay);
    let mut strokes = Vec::new();
    for (line, slot) in lines.iter().zip(slots) {
        for pass in 0..options.pass_count {
            let shape = shape_of(options, *line, &mut random);
            let timing = pass_timing_of(slot, pass, options.pass_count);
            strokes.push(Stroke {
                points: shape.points,
                width: shape.width,
                delay: timing.start,
                duration: timing.length,
            });
        }
    }
    strokes
}

#[derive(Clone, Copy)]
struct Shown {
    is_shown: bool,
    changed_at: f64,
    /// The seconds the pen had moved for when the strokes were hidden.
    drawn_for: f64,
}

/// What the pen has done at the present moment.
#[derive(Clone, Copy)]
struct Moment {
    drawn_for: f64,
    opacity: f64,
    should_reduce_motion: bool,
}

#[track_caller]
fn use_moment(window: &mut Window, cx: &mut App, is_shown: bool, end: f64) -> Moment {
    let should_reduce_motion = use_prefers_reduced_motion(cx);
    let kept = use_hook(window, cx, || {
        CopyValue::new(Shown {
            is_shown: false,
            changed_at: 0.0,
            drawn_for: 0.0,
        })
    });
    let now = now_ms();
    let mut shown = kept.get();
    let has_changed = shown.is_shown != is_shown;
    if has_changed {
        let elapsed = (now - shown.changed_at) / MS_PER_SECOND;
        shown = Shown {
            is_shown,
            changed_at: now,
            drawn_for: elapsed,
        };
        kept.set(shown);
    }
    let elapsed = (now - shown.changed_at) / MS_PER_SECOND;
    let was_never_shown = shown.changed_at == 0.0;
    let mut length = ERASE;
    let mut moment = Moment {
        drawn_for: shown.drawn_for,
        opacity: 1.0 - FADING.ease((elapsed / ERASE).min(1.0)),
        should_reduce_motion,
    };
    if is_shown {
        length = end + FADE_IN;
        moment.drawn_for = elapsed;
        moment.opacity = 1.0;
    }
    if was_never_shown {
        moment.opacity = 0.0;
    }
    let is_moving = elapsed < length && !was_never_shown;
    if is_moving {
        window.request_animation_frame();
    }
    moment
}

impl Moment {
    /// The part of the stroke already drawn, and its opacity.
    fn stroke(self, stroke: &Stroke) -> (f64, f64) {
        let elapsed = self.drawn_for - stroke.delay;
        let is_waiting = elapsed < 0.0;
        if is_waiting {
            return (0.0, 0.0);
        }
        if self.should_reduce_motion {
            let faded = FADING.ease((elapsed / FADE_IN).min(1.0));
            return (1.0, faded * self.opacity);
        }
        let has_ended = elapsed >= stroke.duration;
        if has_ended {
            return (1.0, self.opacity);
        }
        (DRAWING.ease(elapsed / stroke.duration), self.opacity)
    }
}

fn distance_between(from: Point, to: Point) -> f64 {
    let across = to.x - from.x;
    let down = to.y - from.y;
    across.hypot(down)
}

/// The start of a stroke, up to a share of its length.
fn started(points: &[Point], share: f64) -> Vec<Point> {
    let lengths = points
        .windows(2)
        .map(|pair| distance_between(pair[0], pair[1]));
    let whole: f64 = lengths.sum();
    let mut left = whole * share;
    let mut drawn: Vec<Point> = points.first().copied().into_iter().collect();
    for pair in points.windows(2) {
        let length = distance_between(pair[0], pair[1]);
        let is_last = length > left;
        if is_last {
            let part = left / length;
            drawn.push(Point {
                x: pair[0].x + (pair[1].x - pair[0].x) * part,
                y: pair[0].y + (pair[1].y - pair[0].y) * part,
            });
            return drawn;
        }
        left -= length;
        drawn.push(pair[1]);
    }
    drawn
}

fn paint_stroke(points: &[Point], width: f64, line_cap: LineCap, color: Hsla, window: &mut Window) {
    let Some((first, others)) = points.split_first() else {
        return;
    };
    if others.is_empty() {
        return;
    }
    let style = StrokeOptions {
        line_width: width as f32,
        line_cap,
        line_join: LineJoin::Round,
        ..StrokeOptions::default()
    };
    let mut pen = PathBuilder::default().with_style(PathStyle::Stroke(style));
    pen.move_to(point(px(first.x as f32), px(first.y as f32)));
    for next in others {
        pen.line_to(point(px(next.x as f32), px(next.y as f32)));
    }
    if let Ok(path) = pen.build() {
        window.paint_path(path, color);
    }
}

fn line_box_of(bounds: Bounds<Pixels>) -> LineBox {
    LineBox {
        x: f64::from(bounds.left()),
        y: f64::from(bounds.top()),
        width: f64::from(bounds.size.width),
        height: f64::from(bounds.size.height),
    }
}

/// The box of the letters of each row, as tall as the font and not as the line.
fn rows_of(layout: &TextLayout, align: TextAlign) -> Vec<LineBox> {
    let bounds = layout.bounds();
    let line_height = layout.line_height();
    let text = layout.text();
    let mut rows = Vec::new();
    let mut top = bounds.top();
    let mut line_start = 0;
    for line in layout.line_layouts() {
        let height = line.ascent() + line.descent();
        let mut starts = Vec::new();
        for boundary in line.wrap_boundaries() {
            let glyph = &line.runs()[boundary.run_ix].glyphs[boundary.glyph_ix];
            starts.push((glyph.index, glyph.position.x));
        }
        starts.push((line.len(), line.unwrapped_layout.width));
        let mut row_index = 0;
        let mut row_left = px(0.0);
        for (end_index, end) in starts {
            let row_text = &text[line_start + row_index..line_start + end_index];
            let kept_length = row_text.trim_end().len();
            let kept_end = line.unwrapped_layout.x_for_index(row_index + kept_length);
            let width = kept_end - row_left;
            let room = bounds.size.width - width;
            let indent = match align {
                TextAlign::Left => px(0.0),
                TextAlign::Center => room / 2.0,
                TextAlign::Right => room,
            };
            let origin = point(bounds.left() + indent, top + (line_height - height) / 2.0);
            if width >= px(1.0) {
                rows.push(line_box_of(Bounds::new(origin, size(width, height))));
            }
            top += line_height;
            row_index = end_index;
            row_left = end;
        }
        line_start += line.len() + 1;
    }
    rows
}

/// The text of a child that is only text.
fn text_of(child: &mut AnyElement) -> Option<SharedString> {
    if let Some(text) = child.downcast_mut::<&'static str>() {
        return Some(SharedString::new_static(text));
    }
    child.downcast_mut::<SharedString>().cloned()
}

/// The pen of a highlighter, over its parent or under it.
struct Pen {
    options: PenOptions,
    moment: Moment,
    color: Hsla,
    text: Option<TextLayout>,
}

impl Pen {
    fn draw(self, bounds: Bounds<Pixels>, window: &mut Window) {
        let align = window.text_style().text_align;
        let mut lines = vec![line_box_of(bounds)];
        if let Some(text) = &self.text {
            lines = rows_of(text, align);
        }
        let line_cap = self.options.action.line_cap();
        for stroke in strokes_of(&lines, &self.options) {
            let (share, opacity) = self.moment.stroke(&stroke);
            let is_unseen = share == 0.0 || opacity == 0.0;
            if is_unseen {
                continue;
            }
            let points = started(&stroke.points, share);
            let color = self.color.opacity(opacity as f32);
            paint_stroke(&points, stroke.width, line_cap, color, window);
        }
    }
}

pub struct Highlighter {
    key: Key,
    action: HighlighterAction,
    tone: Option<HighlighterTone>,
    stroke_width: f64,
    padding: Option<f64>,
    passes: Option<u32>,
    duration: f64,
    delay: f64,
    show: Option<bool>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Highlighter);
ndekoui_gpui::default_new!(Highlighter);

impl Highlighter {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            action: HighlighterAction::default(),
            tone: None,
            stroke_width: DEFAULT_STROKE_WIDTH,
            padding: None,
            passes: None,
            duration: DEFAULT_DURATION,
            delay: 0.0,
            show: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn action(mut self, action: HighlighterAction) -> Self {
        self.action = action;
        self
    }

    pub fn tone(mut self, tone: HighlighterTone) -> Self {
        self.tone = Some(tone);
        self
    }

    pub fn stroke_width(mut self, stroke_width: f64) -> Self {
        self.stroke_width = stroke_width;
        self
    }

    pub fn padding(mut self, padding: f64) -> Self {
        self.padding = Some(padding);
        self
    }

    pub fn passes(mut self, passes: u32) -> Self {
        self.passes = Some(passes);
        self
    }

    pub fn duration(mut self, duration: f64) -> Self {
        self.duration = duration;
        self
    }

    pub fn delay(mut self, delay: f64) -> Self {
        self.delay = delay;
        self
    }

    pub fn show(mut self, show: bool) -> Self {
        self.show = Some(show);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for Highlighter {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Highlighter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let view = use_in_view_within(
            window,
            cx,
            InViewOptions {
                margin: Some(VIEW_MARGIN),
                once: true,
                ..InViewOptions::default()
            },
        );
        let action = self.action;
        let is_shown = self.show.unwrap_or(view.is_in_view());
        let end = self.delay + self.duration;
        let moment = use_moment(window, cx, is_shown, end);
        let name = action.name();
        let options = PenOptions {
            action,
            seed: seed_of(&format!("{id}-{name}")),
            padding: self.padding.unwrap_or(action.default_padding()),
            stroke_width: self.stroke_width,
            pass_count: self.passes.unwrap_or(action.default_passes()),
            duration: self.duration,
            delay: self.delay,
        };
        let mut children = self.children;
        let mut text = None;
        if let [only] = children.as_mut_slice() {
            text = text_of(only);
        }
        let mut layout = None;
        if let Some(text) = text {
            let styled = StyledText::new(text);
            layout = Some(styled.layout().clone());
            children = vec![styled.into_any_element()];
        }
        let tone = self.tone.unwrap_or(action.default_tone());
        let pen = Pen {
            options,
            moment,
            color: action.color(tone),
            text: layout,
        };
        let layer = canvas(
            |_, _, _| {},
            move |bounds, (), window, _| pen.draw(bounds, window),
        )
        .absolute()
        .inset_0();
        let is_under = action == HighlighterAction::Highlight;
        let look = Look::new().relative().w_fit();
        let mut root = div().look(cn([look, self.look]));
        if is_under {
            root = root.child(layer).children(children);
        } else {
            root = root.children(children).child(layer);
        }
        root.carried(view)
    }
}

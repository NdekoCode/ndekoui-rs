use std::f64::consts::PI;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, use_cleanup_effect};
use ndekoui_dioxus::time::Frames;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

/// How the text is marked.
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

/// The colour of the mark.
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

    /// What the seed of the shape takes, so each action has its own.
    fn name(self) -> &'static str {
        match self {
            Self::Highlight => "highlight",
            Self::Underline => "underline",
            Self::Box => "box",
            Self::Circle => "circle",
            Self::Strike => "strike",
        }
    }

    fn stroke_opacity(self) -> f64 {
        if self == Self::Highlight {
            return BAND_OPACITY;
        }
        1.0
    }

    fn line_cap(self) -> &'static str {
        if self == Self::Highlight {
            return "butt";
        }
        "round"
    }
}

impl HighlighterTone {
    /// Marker fills behind the text: the fill tokens at a low opacity read
    /// in both themes.
    fn band_class(self) -> &'static str {
        match self {
            Self::Primary => "text-primary",
            Self::Success => "text-success",
            Self::Warning => "text-warning",
            Self::Info => "text-info",
            Self::Destructive => "text-destructive",
        }
    }

    /// Pen lines on the page: the text pair of each status, measured for
    /// both themes.
    fn line_class(self) -> &'static str {
        match self {
            Self::Primary => "text-primary",
            Self::Success => "text-success-foreground",
            Self::Warning => "text-warning-foreground",
            Self::Info => "text-info-foreground",
            Self::Destructive => "text-destructive-ink",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

/// One line of the text, in the coordinates of the drawing layer.
#[derive(Clone, Copy, Debug, PartialEq)]
struct LineBox {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct Stroke {
    path: String,
    width: f64,
    /// When the stroke starts, in seconds.
    delay: f64,
    /// How long it takes, in seconds.
    duration: f64,
}

struct StrokeShape {
    path: String,
    width: f64,
}

/// When a line is drawn, in seconds.
#[derive(Clone, Copy)]
struct DrawSlot {
    start: f64,
    length: f64,
}

/// What the strokes of a mark depend on, besides the lines of the text.
#[derive(Clone, Copy)]
struct StrokeOptions {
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

/// With two passes, the second starts while the first is still drawing, as
/// a hand going over it again.
const FIRST_PASS_SHARE: f64 = 0.7;

const SECOND_PASS_OFFSET: f64 = 0.3;

const BAND_OPACITY: f64 = 0.35;

const BAND_THICKNESS: f64 = 0.8;

const BAND_CENTRE: f64 = 0.55;

const STRIKE_LINE: f64 = 0.52;

const CIRCLE_STEPS: u32 = 16;

const START_ANGLE: f64 = PI * -0.62;

const FULL_TURN_AND_OVERLAP: f64 = PI * 2.15;

const LAYER_CLASS: &str = "pointer-events-none absolute top-0 left-0 size-px overflow-visible";

/// The stroke's own length is 1, so an offset of 1 hides it all and an
/// offset of 0 shows it all.
const HIDDEN_STROKE: &str = "opacity:0;stroke-dasharray:1 1;stroke-dashoffset:1";

const SHOWN_STROKE: &str = "opacity:1;stroke-dasharray:1 1;stroke-dashoffset:0";

const ERASING: &str =
    "transition:opacity 0.15s cubic-bezier(0.23,1,0.32,1),stroke-dashoffset 0s linear 0.15s";

fn seed_of(text: &str) -> u32 {
    let mut hash = HASH_START;
    for character in text.chars() {
        hash ^= u32::from(character);
        hash = hash.wrapping_mul(HASH_PRIME);
    }
    hash
}

/// A seeded generator, so a mark keeps its shape when the text wraps anew.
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

    /// The next number, from 0 to 1.
    fn next(&mut self) -> f64 {
        let product = self.state * MULTIPLIER;
        self.state = product % MODULUS;
        let offset = self.state - 1;
        offset as f64 / LAST_STATE as f64
    }

    /// The next number, from `-amount` to `amount`.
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

fn rounded_of(value: f64) -> f64 {
    let scaled = value * 100.0;
    scaled.round() / 100.0
}

fn point_text_of(point: Point) -> String {
    let x = rounded_of(point.x);
    let y = rounded_of(point.y);
    format!("{x} {y}")
}

fn horizontal_stroke_of(left: f64, right: f64, y: f64, random: &mut Random, wobble: f64) -> String {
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
    let start_text = point_text_of(start);
    let first_text = point_text_of(first);
    let second_text = point_text_of(second);
    let end_text = point_text_of(end);
    format!("M {start_text} C {first_text}, {second_text}, {end_text}")
}

fn bowed_side_of(from: Point, to: Point, random: &mut Random) -> String {
    let middle = Point {
        x: (from.x + to.x) / 2.0,
        y: (from.y + to.y) / 2.0,
    };
    let control = random.nudge(middle, 1.5);
    let control_text = point_text_of(control);
    let end_text = point_text_of(to);
    format!("Q {control_text} {end_text}")
}

fn box_path_of(line: LineBox, padding: f64, random: &mut Random) -> String {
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
    let start_text = point_text_of(top_left);
    let sides = [
        format!("M {start_text}"),
        bowed_side_of(top_left, top_right, random),
        bowed_side_of(top_right, bottom_right, random),
        bowed_side_of(bottom_right, bottom_left, random),
        bowed_side_of(bottom_left, closing, random),
    ];
    sides.join(" ")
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

/// A curve through every point: Catmull-Rom written as cubic Bézier
/// segments.
fn smooth_path_of(points: &[Point]) -> String {
    let Some(first) = points.first() else {
        return String::new();
    };
    let start_text = point_text_of(*first);
    let mut segments = vec![format!("M {start_text}")];
    for (index, pair) in points.windows(2).enumerate() {
        let current = pair[0];
        let next = pair[1];
        let previous_index = index.saturating_sub(1);
        let previous = points[previous_index];
        let after = points.get(index + 2).copied().unwrap_or(next);
        let first_control = control_after_of(previous, current, next);
        let second_control = control_before_of(current, next, after);
        let first_text = point_text_of(first_control);
        let second_text = point_text_of(second_control);
        let next_text = point_text_of(next);
        segments.push(format!("C {first_text}, {second_text}, {next_text}"));
    }
    segments.join(" ")
}

/// A loop that starts at the upper left, goes once around and runs a little
/// past its start, slightly wider.
fn circle_path_of(line: LineBox, padding: f64, random: &mut Random) -> String {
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
    smooth_path_of(&points)
}

fn shape_of(options: &StrokeOptions, line: LineBox, random: &mut Random) -> StrokeShape {
    let padding = options.padding;
    let width = options.stroke_width;
    let left = line.x - padding;
    let right = line.x + line.width + padding;
    match options.action {
        HighlighterAction::Highlight => {
            let centre = line.y + line.height * BAND_CENTRE;
            let path = horizontal_stroke_of(left, right, centre, random, 1.0);
            let thickness = line.height * BAND_THICKNESS;
            StrokeShape {
                path,
                width: thickness,
            }
        }
        HighlighterAction::Underline => {
            let bottom = line.y + line.height + padding;
            let path = horizontal_stroke_of(left, right, bottom, random, 1.5);
            StrokeShape { path, width }
        }
        HighlighterAction::Strike => {
            let middle = line.y + line.height * STRIKE_LINE;
            let path = horizontal_stroke_of(left, right, middle, random, 1.2);
            StrokeShape { path, width }
        }
        HighlighterAction::Box => {
            let path = box_path_of(line, padding, random);
            StrokeShape { path, width }
        }
        HighlighterAction::Circle => {
            let path = circle_path_of(line, padding, random);
            StrokeShape { path, width }
        }
    }
}

/// Wrapped lines are drawn one after the other, each for its share of the
/// whole length.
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

fn strokes_of(lines: &[LineBox], options: &StrokeOptions) -> Vec<Stroke> {
    let mut random = Random::new(options.seed);
    let slots = slots_of(lines, options.duration, options.delay);
    let mut strokes = Vec::new();
    for (line, slot) in lines.iter().zip(slots) {
        for pass in 0..options.pass_count {
            let shape = shape_of(options, *line, &mut random);
            let timing = pass_timing_of(slot, pass, options.pass_count);
            strokes.push(Stroke {
                path: shape.path,
                width: shape.width,
                delay: timing.start,
                duration: timing.length,
            });
        }
    }
    strokes
}

/// The stroke draws itself along its path.
fn drawing_of(stroke: &Stroke) -> String {
    let delay = stroke.delay;
    let duration = stroke.duration;
    let line = format!("stroke-dashoffset {duration}s cubic-bezier(0.65,0,0.35,1) {delay}s");
    format!("transition:opacity 0.01s linear {delay}s,{line}")
}

/// Under reduced motion the whole stroke fades in.
fn fading_in_of(stroke: &Stroke) -> String {
    let delay = stroke.delay;
    let fade = format!("opacity 0.2s cubic-bezier(0.23,1,0.32,1) {delay}s");
    format!("transition:{fade},stroke-dashoffset 0s")
}

fn stroke_style_of(stroke: &Stroke, is_shown: bool, should_reduce_motion: bool) -> String {
    if !is_shown {
        return format!("{HIDDEN_STROKE};{ERASING}");
    }
    if should_reduce_motion {
        let fading = fading_in_of(stroke);
        return format!("{SHOWN_STROKE};{fading}");
    }
    let drawing = drawing_of(stroke);
    format!("{SHOWN_STROKE};{drawing}")
}

fn root_class_of(action: HighlighterAction, caller_class: &str) -> String {
    if action == HighlighterAction::Highlight {
        return cn(&["relative", "isolate", caller_class]);
    }
    cn(&["relative", caller_class])
}

fn layer_class_of(action: HighlighterAction, tone: Option<HighlighterTone>) -> String {
    let tone = tone.unwrap_or(action.default_tone());
    if action == HighlighterAction::Highlight {
        return cn(&[LAYER_CLASS, tone.band_class(), "-z-10"]);
    }
    cn(&[LAYER_CLASS, tone.line_class()])
}

/// Where the script takes the mark of the text it watches.
const MARK_SLOT: &str = "__MARK__";

/// What tells the script the text goes away.
const CLOSE: &str = "close";

/// Sends whether the text has been in view and the lines it runs over, as
/// `[x, y, width, height]` in the coordinates of the drawing layer, each
/// time one of them changes. The lines are measured once the fonts are
/// loaded, and again when the first block around the text changes size. The
/// script runs in the page, since Dioxus desktop and mobile run Rust
/// outside the webview.
const WATCH: &str = r#"
await new Promise(requestAnimationFrame);
const root = document.querySelector(`[data-ndekoui-highlighter="__MARK__"]`);
const layer = root?.querySelector(':scope > svg');
if (!layer) {
  return;
}
let isInView = false;
let lines = [];
let lastSent = '';
function send() {
  const state = [isInView, lines];
  const written = JSON.stringify(state);
  if (written === lastSent) {
    return;
  }
  lastSent = written;
  dioxus.send(state);
}
function isInline(element) {
  const display = getComputedStyle(element).display;
  return display.startsWith('inline');
}
function blockAround(element) {
  let current = element.parentElement;
  while (current && isInline(current)) {
    current = current.parentElement;
  }
  return current ?? document.body;
}
function measure() {
  const origin = layer.getBoundingClientRect();
  const fragments = Array.from(root.getClientRects());
  const filled = fragments.filter((fragment) => fragment.width >= 1);
  lines = filled.map((fragment) => {
    const x = fragment.left - origin.left;
    const y = fragment.top - origin.top;
    return [x, y, fragment.width, fragment.height];
  });
  send();
}
function follow(entries) {
  const hasShown = entries.some((entry) => entry.isIntersecting);
  if (!hasShown) {
    return;
  }
  viewObserver.disconnect();
  isInView = true;
  send();
}
const viewObserver = new IntersectionObserver(follow, {
  rootMargin: '0px 0px -10% 0px',
});
viewObserver.observe(root);
const sizeObserver = new ResizeObserver(measure);
sizeObserver.observe(blockAround(root));
let isWatching = true;
document.fonts.ready.then(() => {
  if (isWatching) {
    measure();
  }
});
await dioxus.recv();
isWatching = false;
viewObserver.disconnect();
sizeObserver.disconnect();
"#;

/// The number of the next text watched.
static NEXT_TEXT: AtomicU64 = AtomicU64::new(0);

/// What the script sends: whether the text has been in view, and its lines.
type PageState = (bool, Vec<[f64; 4]>);

/// The text in the page: write `"data-ndekoui-highlighter": text.mark()`
/// on it and set `is_mounted` once it has mounted.
#[derive(Clone, Copy)]
struct WatchedText {
    number: u64,
    is_mounted: Signal<bool>,
    is_in_view: Signal<bool>,
    lines: Signal<Vec<LineBox>>,
}

impl WatchedText {
    /// The value of the mark. It comes once the text has mounted, so the
    /// server render matches React's.
    fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        let number = self.number;
        Some(number.to_string())
    }
}

fn next_text_number() -> u64 {
    NEXT_TEXT.fetch_add(1, Ordering::Relaxed)
}

fn line_box_of(measured: [f64; 4]) -> LineBox {
    let [x, y, width, height] = measured;
    LineBox {
        x,
        y,
        width,
        height,
    }
}

async fn listen(mut is_in_view: Signal<bool>, mut lines: Signal<Vec<LineBox>>, mut script: Eval) {
    loop {
        let received = script.recv::<PageState>().await;
        match received {
            Ok((in_view, measured)) => {
                is_in_view.set(in_view);
                let boxes = measured.into_iter().map(line_box_of);
                lines.set(boxes.collect());
            }
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

fn use_watched_text() -> WatchedText {
    let number = use_hook(next_text_number);
    let is_mounted = use_signal(|| false);
    let is_in_view = use_signal(|| false);
    let lines = use_signal(Vec::<LineBox>::new);
    // Effects run once the page has the render, and never on the server.
    use_cleanup_effect(move || {
        let has_mounted = is_mounted();
        if !has_mounted {
            return;
        }
        let mark = number.to_string();
        let source = WATCH.replace(MARK_SLOT, &mark);
        let script = document::eval(&source);
        spawn(listen(is_in_view, lines, script));
        on_cleanup(move || {
            let _ = script.send(CLOSE);
        });
    });
    WatchedText {
        number,
        is_mounted,
        is_in_view,
        lines,
    }
}

/// Marks a piece of text by hand once it is in view: a marker band, an
/// underline, a box, a circle or a strike that draws itself, one line of
/// the text after the other. Under reduced motion the mark fades in.
#[component]
pub fn Highlighter(
    /// How the text is marked.
    #[props(default)]
    action: HighlighterAction,
    /// The colour of the mark: `Warning` for a highlight and `Primary` for
    /// the other actions when left out.
    tone: Option<HighlighterTone>,
    /// The thickness of the pen, in pixels. A highlight follows the height
    /// of the line instead.
    #[props(default = DEFAULT_STROKE_WIDTH)]
    stroke_width: f64,
    /// The room between the text and the mark, in pixels: 2, or 5 for a box
    /// and 8 for a circle, when left out.
    padding: Option<f64>,
    /// How many times the pen goes over the text, one or two: once for a
    /// highlight and twice for the other actions when left out.
    passes: Option<u32>,
    /// How long the whole mark takes to draw, in seconds.
    #[props(default = DEFAULT_DURATION)]
    duration: f64,
    /// The wait before the mark starts, in seconds.
    #[props(default)]
    delay: f64,
    /// Draws or erases the mark. Left out, the mark draws once the text is
    /// in view.
    show: Option<bool>,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let id = use_id();
    let text = use_watched_text();
    let mut is_mounted = text.is_mounted;
    let is_in_view = text.is_in_view;
    let is_shown = show.unwrap_or(is_in_view());
    let name = action.name();
    let options = StrokeOptions {
        action,
        seed: seed_of(&format!("{id}-{name}")),
        padding: padding.unwrap_or(action.default_padding()),
        stroke_width,
        pass_count: passes.unwrap_or(action.default_passes()),
        duration,
        delay,
    };
    let strokes = strokes_of(&text.lines.read(), &options);
    let caller_class = class.unwrap_or_default();

    rsx! {
        span {
            class: root_class_of(action, &caller_class),
            "data-ndekoui-highlighter": text.mark(),
            onmounted: move |_| is_mounted.set(true),
            {children}
            svg {
                "aria-hidden": "true",
                "fill": "none",
                class: layer_class_of(action, tone),
                for (index , stroke) in strokes.into_iter().enumerate() {
                    StrokePath {
                        key: "{index}",
                        stroke,
                        action,
                        is_shown,
                    }
                }
            }
        }
    }
}

/// One stroke of the pen. It is in the page hidden for a frame first, so
/// its transition has something to start from.
#[component]
fn StrokePath(stroke: Stroke, action: HighlighterAction, is_shown: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut has_painted = use_signal(|| false);
    use_future(move || async move {
        let mut frames = Frames::start();
        let _ = frames.next().await;
        let _ = frames.next().await;
        has_painted.set(true);
    });
    let is_drawn = is_shown && has_painted();
    let style = stroke_style_of(&stroke, is_drawn, should_reduce_motion());
    let opacity = action.stroke_opacity();

    rsx! {
        path {
            "d": stroke.path,
            "pathLength": "1",
            "stroke": "currentColor",
            "stroke-width": "{stroke.width}",
            "stroke-opacity": "{opacity}",
            "stroke-linecap": action.line_cap(),
            "stroke-linejoin": "round",
            style,
        }
    }
}

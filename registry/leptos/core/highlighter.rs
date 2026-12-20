use std::f64::consts::PI;

use leptos::html::Span;
use leptos::prelude::*;
use leptos::svg::Svg;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::futures::JsFuture;
use leptos::web_sys::js_sys::{Array, Promise, Reflect};
use leptos::web_sys::{
    DomRect, Element, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit,
    ResizeObserver,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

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

/// Shrinks the window's lower edge, so the mark waits until the text is
/// well in view.
const IN_VIEW_MARGIN: &str = "0px 0px -10% 0px";

type EntriesCallback = Closure<dyn FnMut(Array, IntersectionObserver)>;

/// Says once that the text is in view, as motion's `useInView` with `once`,
/// until it is dropped.
struct ViewWatch {
    observer: IntersectionObserver,
    _on_entries: EntriesCallback,
}

fn is_intersecting(entry: JsValue) -> bool {
    let entry: IntersectionObserverEntry = entry.unchecked_into();
    entry.is_intersecting()
}

impl ViewWatch {
    fn start(element: &Element, is_in_view: RwSignal<bool>) -> Option<Self> {
        let on_entries =
            EntriesCallback::new(move |entries: Array, observer: IntersectionObserver| {
                let has_shown = entries.iter().any(is_intersecting);
                if !has_shown {
                    return;
                }
                observer.disconnect();
                is_in_view.try_set(true);
            });
        let settings = IntersectionObserverInit::new();
        settings.set_root_margin(IN_VIEW_MARGIN);
        let callback = on_entries.as_ref().unchecked_ref();
        let observer = IntersectionObserver::new_with_options(callback, &settings).ok()?;
        observer.observe(element);
        Some(Self {
            observer,
            _on_entries: on_entries,
        })
    }
}

impl Drop for ViewWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// Measures the lines each time the block around the text changes size,
/// until it is dropped.
struct WrapWatch {
    observer: ResizeObserver,
    _on_resize: Closure<dyn FnMut()>,
}

impl WrapWatch {
    fn start(block: &Element, measure: impl Fn() + 'static) -> Option<Self> {
        let on_resize = Closure::<dyn FnMut()>::new(measure);
        let callback = on_resize.as_ref().unchecked_ref();
        let observer = ResizeObserver::new(callback).ok()?;
        observer.observe(block);
        Some(Self {
            observer,
            _on_resize: on_resize,
        })
    }
}

impl Drop for WrapWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

fn is_inline(element: &Element) -> bool {
    let Ok(Some(style)) = window().get_computed_style(element) else {
        return false;
    };
    let display = style.get_property_value("display").unwrap_or_default();
    display.starts_with("inline")
}

/// The first block around the text: its size changes whenever the text may
/// wrap differently.
fn block_around(element: &Element) -> Option<Element> {
    let mut current = element.parent_element();
    while let Some(ancestor) = current {
        if !is_inline(&ancestor) {
            return Some(ancestor);
        }
        current = ancestor.parent_element();
    }
    None
}

fn line_box_of(fragment: &DomRect, origin: &DomRect) -> LineBox {
    LineBox {
        x: fragment.left() - origin.left(),
        y: fragment.top() - origin.top(),
        width: fragment.width(),
        height: fragment.height(),
    }
}

/// One box per line the text runs over, in the coordinates of the drawing
/// layer.
fn line_boxes_of(root: &Element, layer: &Element) -> Vec<LineBox> {
    let origin = layer.get_bounding_client_rect();
    let fragments = root.get_client_rects();
    let mut lines = Vec::new();
    for index in 0..fragments.length() {
        let Some(fragment) = fragments.get(index) else {
            continue;
        };
        let line = line_box_of(&fragment, &origin);
        let is_empty = line.width < 1.0;
        if !is_empty {
            lines.push(line);
        }
    }
    lines
}

/// Settles once the page's fonts are loaded.
fn fonts_ready() -> Option<Promise> {
    let fonts = Reflect::get(&document(), &JsValue::from_str("fonts")).ok()?;
    let ready = Reflect::get(&fonts, &JsValue::from_str("ready")).ok()?;
    ready.dyn_into::<Promise>().ok()
}

fn measure_after_fonts(measure: impl Fn() + 'static) {
    let Some(ready) = fonts_ready() else {
        return;
    };
    spawn_local(async move {
        let _ = JsFuture::from(ready).await;
        measure();
    });
}

/// The lines of the text, measured in the page and again whenever it may
/// wrap differently.
fn use_line_boxes(root: NodeRef<Span>, layer: NodeRef<Svg>) -> Memo<Vec<LineBox>> {
    let measured = RwSignal::new(Vec::<LineBox>::new());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(root) = root.get() else {
            return;
        };
        let Some(layer) = layer.get() else {
            return;
        };
        let root: Element = root.unchecked_into();
        let layer: Element = layer.unchecked_into();
        let Some(block) = block_around(&root) else {
            return;
        };
        let measure = move || {
            let lines = line_boxes_of(&root, &layer);
            measured.try_set(lines);
        };
        let watch = WrapWatch::start(&block, measure.clone());
        // Owned by this run of the effect, so the watch is dropped, which
        // stops it, when the effect runs again or goes away.
        StoredValue::new_local(watch);
        measure_after_fonts(measure);
    });
    Memo::new(move |_| measured.get())
}

fn use_seen_once(root: NodeRef<Span>) -> RwSignal<bool> {
    let is_in_view = RwSignal::new(false);
    Effect::new(move |_| {
        let Some(root) = root.get() else {
            return;
        };
        let element: Element = root.unchecked_into();
        let watch = ViewWatch::start(&element, is_in_view);
        StoredValue::new_local(watch);
    });
    is_in_view
}

/// Marks a piece of text by hand once it is in view: a marker band, an
/// underline, a box, a circle or a strike that draws itself, one line of
/// the text after the other. Under reduced motion the mark fades in.
#[component]
pub fn Highlighter(
    /// How the text is marked.
    #[prop(into, optional)]
    action: Signal<HighlighterAction>,
    /// The colour of the mark: `Warning` for a highlight and `Primary` for
    /// the other actions when left out.
    #[prop(into, optional)]
    tone: MaybeProp<HighlighterTone>,
    /// The thickness of the pen, in pixels. A highlight follows the height
    /// of the line instead.
    #[prop(into, default = Signal::stored(DEFAULT_STROKE_WIDTH))]
    stroke_width: Signal<f64>,
    /// The room between the text and the mark, in pixels: 2, or 5 for a box
    /// and 8 for a circle, when left out.
    #[prop(into, optional)]
    padding: MaybeProp<f64>,
    /// How many times the pen goes over the text, one or two: once for a
    /// highlight and twice for the other actions when left out.
    #[prop(into, optional)]
    passes: MaybeProp<u32>,
    /// How long the whole mark takes to draw, in seconds.
    #[prop(into, default = Signal::stored(DEFAULT_DURATION))]
    duration: Signal<f64>,
    /// The wait before the mark starts, in seconds.
    #[prop(into, optional)]
    delay: Signal<f64>,
    /// Draws or erases the mark. Left out, the mark draws once the text is
    /// in view.
    #[prop(into, optional)]
    show: MaybeProp<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let root = NodeRef::<Span>::new();
    let layer = NodeRef::<Svg>::new();
    let id = use_id();
    let is_in_view = use_seen_once(root);
    let lines = use_line_boxes(root, layer);
    let is_shown = Signal::derive(move || {
        let chosen = show.get();
        chosen.unwrap_or(is_in_view.get())
    });
    let strokes = Memo::new(move |_| {
        let action = action.get();
        let name = action.name();
        let options = StrokeOptions {
            action,
            seed: seed_of(&format!("{id}-{name}")),
            padding: padding.get().unwrap_or(action.default_padding()),
            stroke_width: stroke_width.get(),
            pass_count: passes.get().unwrap_or(action.default_passes()),
            duration: duration.get(),
            delay: delay.get(),
        };
        lines.with(|lines| strokes_of(lines, &options))
    });
    let stroke_places = move || {
        let count = strokes.with(Vec::len);
        0..count
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        root_class_of(action.get(), &caller_class)
    };

    view! {
        <span node_ref=root class=root_class>
            {children()}
            <svg
                node_ref=layer
                aria-hidden="true"
                fill="none"
                class=move || layer_class_of(action.get(), tone.get())
            >
                <For each=stroke_places key=|index| *index let:index>
                    <StrokePath index=index strokes=strokes action=action is_shown=is_shown />
                </For>
            </svg>
        </span>
    }
}

/// One stroke of the pen. It is in the page hidden for a frame first, so
/// its transition has something to start from.
#[component]
fn StrokePath(
    index: usize,
    strokes: Memo<Vec<Stroke>>,
    action: Signal<HighlighterAction>,
    is_shown: Signal<bool>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let has_painted = RwSignal::new(false);
    Effect::new(move |_| {
        request_animation_frame(move || {
            request_animation_frame(move || {
                has_painted.try_set(true);
            });
        });
    });
    // A stroke leaves the list just before its path leaves the page.
    let last_stroke = Memo::new(move |last: Option<&Option<Stroke>>| {
        let current = strokes.with(|strokes| strokes.get(index).cloned());
        let previous = last.cloned().flatten();
        current.or(previous)
    });
    let path = move || last_stroke.get().map(|stroke| stroke.path);
    let width = move || last_stroke.get().map(|stroke| stroke.width);
    let style = move || {
        let stroke = last_stroke.get()?;
        let is_drawn = is_shown.get() && has_painted.get();
        Some(stroke_style_of(
            &stroke,
            is_drawn,
            should_reduce_motion.get(),
        ))
    };

    view! {
        <path
            d=path
            pathLength="1"
            stroke="currentColor"
            stroke-width=width
            stroke-opacity=move || action.get().stroke_opacity()
            stroke-linecap=move || action.get().line_cap()
            stroke-linejoin="round"
            style=style
        ></path>
    }
}

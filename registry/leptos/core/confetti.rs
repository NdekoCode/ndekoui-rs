//! A burst of confetti drawn on a canvas over the page, in the brand
//! colours and with no package. The canvas's 2D context is reached through
//! its methods by name, as the crates bind no canvas drawing.

use std::cell::RefCell;
use std::f64::consts::{PI, TAU};

use leptos::ev;
use leptos::ev::MouseEvent;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{Array, Function, Math, Reflect};
use leptos::web_sys::{Element, HtmlCanvasElement};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

/// The shape of one piece.
#[derive(Clone, Copy, Debug)]
pub enum ConfettiShape {
    Square,
    Circle,
    Ribbon,
}

/// How a burst is thrown. `ConfettiOptions::default()` holds ndekoui's
/// defaults: take the fields you change and `..ConfettiOptions::default()`.
#[derive(Clone, Debug)]
pub struct ConfettiOptions {
    pub particle_count: u32,
    /// The element whose centre the burst starts from. `None` starts it
    /// from the middle of the viewport.
    pub origin: Option<Element>,
    /// Degrees from the right, counter-clockwise: 90 throws straight up.
    pub angle: f64,
    /// Degrees the pieces fan out over, around `angle`.
    pub spread: f64,
    pub velocity: f64,
    /// The share of its speed a piece keeps from one frame to the next.
    pub decay: f64,
    pub gravity: f64,
    /// Sideways speed added to every piece.
    pub drift: f64,
    /// Milliseconds a piece flies before it has faded.
    pub duration: f64,
    /// Colours, or `var(--token)` read from the document.
    pub colors: &'static [&'static str],
    pub shapes: &'static [ConfettiShape],
    /// Scales the size of every piece.
    pub scalar: f64,
}

impl Default for ConfettiOptions {
    fn default() -> Self {
        Self {
            particle_count: 60,
            origin: None,
            angle: 90.0,
            spread: 60.0,
            velocity: 32.0,
            decay: 0.9,
            gravity: 1.0,
            drift: 0.0,
            duration: 3000.0,
            colors: DEFAULT_COLORS,
            shapes: DEFAULT_SHAPES,
            scalar: 1.0,
        }
    }
}

const FRAME_MS: f64 = 1000.0 / 60.0;

const MAX_STEP_MS: f64 = 50.0;

const FADE_SHARE: f64 = 0.35;

const STILL_LIFETIME_MS: f64 = 900.0;

const STILL_SCATTER: f64 = 80.0;

/// Under reduced motion, this share of the pieces fades in place.
const STILL_SHARE: f64 = 0.4;

/// A backing store above two device pixels a point costs four times the
/// fill for a picture nobody sees sharper.
const MAX_PIXEL_RATIO: f64 = 2.0;

const DEFAULT_COLORS: &[&str] = &[
    "var(--primary)",
    "var(--primary-ink)",
    "var(--muted-foreground)",
];

const DEFAULT_SHAPES: &[ConfettiShape] = &[
    ConfettiShape::Ribbon,
    ConfettiShape::Square,
    ConfettiShape::Circle,
];

const STAGE_STYLE: &str =
    "position:fixed;inset:0;width:100%;height:100%;pointer-events:none;z-index:100";

const REDUCED_MOTION_QUERY: &str = "(prefers-reduced-motion: reduce)";

#[derive(Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
}

struct Particle {
    x: f64,
    y: f64,
    speed_x: f64,
    speed_y: f64,
    fall: f64,
    drift: f64,
    decay: f64,
    rotation: f64,
    spin: f64,
    flip: f64,
    flip_speed: f64,
    wobble: f64,
    wobble_speed: f64,
    size: f64,
    color: String,
    shape: ConfettiShape,
    opacity: f64,
    age: f64,
    lifetime: f64,
    is_still: bool,
}

/// The method `name` of `object`, when it has one.
fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

/// Calls `function` on `object` with numbers.
fn call_with(function: &Function, object: &JsValue, values: &[f64]) {
    let arguments = Array::new();
    for value in values {
        let argument = JsValue::from_f64(*value);
        arguments.push(&argument);
    }
    let _ = function.apply(object, &arguments);
}

fn set_property(object: &JsValue, name: &str, value: &JsValue) {
    let key = JsValue::from_str(name);
    let _ = Reflect::set(object, &key, value);
}

/// The canvas's 2D context, reached through its methods by name.
struct Pen {
    context: JsValue,
    set_transform: Function,
    clear_rect: Function,
    save: Function,
    restore: Function,
    translate: Function,
    rotate: Function,
    scale: Function,
    fill_rect: Function,
    begin_path: Function,
    arc: Function,
    fill: Function,
}

impl Pen {
    fn of(context: JsValue) -> Option<Self> {
        Some(Self {
            set_transform: method_of(&context, "setTransform")?,
            clear_rect: method_of(&context, "clearRect")?,
            save: method_of(&context, "save")?,
            restore: method_of(&context, "restore")?,
            translate: method_of(&context, "translate")?,
            rotate: method_of(&context, "rotate")?,
            scale: method_of(&context, "scale")?,
            fill_rect: method_of(&context, "fillRect")?,
            begin_path: method_of(&context, "beginPath")?,
            arc: method_of(&context, "arc")?,
            fill: method_of(&context, "fill")?,
            context,
        })
    }

    fn set_alpha(&self, alpha: f64) {
        let value = JsValue::from_f64(alpha);
        set_property(&self.context, "globalAlpha", &value);
    }

    fn set_fill(&self, color: &str) {
        let value = JsValue::from_str(color);
        set_property(&self.context, "fillStyle", &value);
    }

    /// Draws in points: one unit is `ratio` device pixels.
    fn scale_to(&self, ratio: f64) {
        let values = [ratio, 0.0, 0.0, ratio, 0.0, 0.0];
        call_with(&self.set_transform, &self.context, &values);
    }

    fn clear_rect(&self, width: f64, height: f64) {
        let values = [0.0, 0.0, width, height];
        call_with(&self.clear_rect, &self.context, &values);
    }

    fn save(&self) {
        call_with(&self.save, &self.context, &[]);
    }

    fn restore(&self) {
        call_with(&self.restore, &self.context, &[]);
    }

    fn translate(&self, x: f64, y: f64) {
        call_with(&self.translate, &self.context, &[x, y]);
    }

    fn rotate(&self, angle: f64) {
        call_with(&self.rotate, &self.context, &[angle]);
    }

    fn scale(&self, x: f64, y: f64) {
        call_with(&self.scale, &self.context, &[x, y]);
    }

    fn fill_rect(&self, x: f64, y: f64, width: f64, height: f64) {
        let values = [x, y, width, height];
        call_with(&self.fill_rect, &self.context, &values);
    }

    fn fill_circle(&self, radius: f64) {
        let values = [0.0, 0.0, radius, 0.0, TAU];
        call_with(&self.begin_path, &self.context, &[]);
        call_with(&self.arc, &self.context, &values);
        call_with(&self.fill, &self.context, &[]);
    }
}

/// The canvas over the page while pieces fly. One stage serves every burst.
struct Stage {
    canvas: HtmlCanvasElement,
    pen: Pen,
    particles: Vec<Particle>,
    last_time: f64,
    pixel_ratio: f64,
    on_resize: WindowListenerHandle,
}

thread_local! {
    static STAGE: RefCell<Option<Stage>> = const { RefCell::new(None) };
}

fn random_between(min: f64, max: f64) -> f64 {
    let span = max - min;
    min + Math::random() * span
}

fn pick_from<Item>(items: &[Item]) -> Option<&Item> {
    let length = items.len() as f64;
    let place = Math::random() * length;
    let index = place.floor() as usize;
    items.get(index)
}

/// An empty list gives no colour, which the canvas ignores.
fn color_from(colors: &[String]) -> String {
    let Some(color) = pick_from(colors) else {
        return String::new();
    };
    color.clone()
}

/// An empty list draws squares.
fn shape_from(shapes: &[ConfettiShape]) -> ConfettiShape {
    let Some(shape) = pick_from(shapes) else {
        return ConfettiShape::Square;
    };
    *shape
}

fn prefers_reduced_motion() -> bool {
    let query = window().match_media(REDUCED_MOTION_QUERY);
    let Ok(Some(query)) = query else {
        return false;
    };
    query.matches()
}

/// The page's clock in milliseconds, as `performance.now()` reads it: the
/// clock of animation frames.
fn clock_now() -> f64 {
    let performance = window().performance();
    performance.map(|clock| clock.now()).unwrap_or_default()
}

fn is_token_char(character: char) -> bool {
    matches!(character, 'a'..='z' | 'A'..='Z' | '0'..='9' | '_' | '-')
}

/// `--token` when `color` is `var(--token)`.
fn token_of(color: &str) -> Option<&str> {
    let trimmed = color.trim();
    let inner = trimmed.strip_prefix("var(")?;
    let token = inner.strip_suffix(')')?;
    let name = token.strip_prefix("--")?;
    let is_empty = name.is_empty();
    let is_word = name.chars().all(is_token_char);
    if is_empty || !is_word {
        return None;
    }
    Some(token)
}

fn token_value_of(token: &str) -> String {
    let Some(root) = document().document_element() else {
        return String::new();
    };
    let styles = window().get_computed_style(&root);
    let Ok(Some(styles)) = styles else {
        return String::new();
    };
    styles.get_property_value(token).unwrap_or_default()
}

/// Canvas cannot read CSS variables, so `var(--token)` colours are resolved
/// against the document first.
fn resolve_color(color: &str) -> String {
    let Some(token) = token_of(color) else {
        return color.to_string();
    };
    let value = token_value_of(token);
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return "currentColor".to_string();
    }
    trimmed.to_string()
}

fn length_of(read: Result<JsValue, JsValue>) -> f64 {
    let Ok(length) = read else {
        return 0.0;
    };
    length.as_f64().unwrap_or_default()
}

fn origin_point_of(origin: Option<&Element>) -> Point {
    let Some(element) = origin else {
        let width = length_of(window().inner_width());
        let height = length_of(window().inner_height());
        return Point {
            x: width / 2.0,
            y: height / 2.0,
        };
    };
    let rect = element.get_bounding_client_rect();
    let centre_x = rect.left() + rect.width() / 2.0;
    let centre_y = rect.top() + rect.height() / 2.0;
    Point {
        x: centre_x,
        y: centre_y,
    }
}

fn known_ratio_of(ratio: f64) -> f64 {
    if ratio > 0.0 {
        return ratio;
    }
    1.0
}

/// Sizes the backing store for the viewport on this screen, and gives the
/// pixel ratio it used.
fn fit_canvas(canvas: &HtmlCanvasElement) -> f64 {
    let screen_ratio = window().device_pixel_ratio();
    let known_ratio = known_ratio_of(screen_ratio);
    let pixel_ratio = known_ratio.min(MAX_PIXEL_RATIO);
    let Some(viewport) = document().document_element() else {
        return pixel_ratio;
    };
    let viewport_width = f64::from(viewport.client_width());
    let viewport_height = f64::from(viewport.client_height());
    let width = viewport_width * pixel_ratio;
    let height = viewport_height * pixel_ratio;
    canvas.set_width(width as u32);
    canvas.set_height(height as u32);
    pixel_ratio
}

fn resize_stage() {
    STAGE.with_borrow_mut(|kept| {
        let Some(stage) = kept.as_mut() else {
            return;
        };
        stage.pixel_ratio = fit_canvas(&stage.canvas);
    });
}

fn create_stage() -> Option<Stage> {
    let element = document().create_element("canvas").ok()?;
    let canvas = element.dyn_into::<HtmlCanvasElement>().ok()?;
    let context = canvas.get_context("2d").ok().flatten()?;
    let pen = Pen::of(context.into())?;
    let _ = canvas.set_attribute("aria-hidden", "true");
    let _ = canvas.set_attribute("style", STAGE_STYLE);
    let body = document().body()?;
    let _ = body.append_child(&canvas);
    let pixel_ratio = fit_canvas(&canvas);
    let on_resize = window_event_listener(ev::resize, |_| resize_stage());
    Some(Stage {
        canvas,
        pen,
        particles: Vec::new(),
        last_time: clock_now(),
        pixel_ratio,
        on_resize,
    })
}

fn remove_stage(stage: Stage) {
    stage.on_resize.remove();
    stage.canvas.remove();
}

fn move_particle(particle: &mut Particle, steps: f64) {
    let decay_over_steps = particle.decay.powf(steps);
    particle.speed_x *= decay_over_steps;
    particle.speed_y *= decay_over_steps;
    particle.wobble += particle.wobble_speed * steps;
    particle.flip += particle.flip_speed * steps;
    particle.rotation += particle.spin * steps;
    let sway = particle.wobble.sin() * 0.6;
    particle.x += (particle.speed_x + particle.drift + sway) * steps;
    particle.y += (particle.speed_y + particle.fall) * steps;
}

fn fade_of(particle: &Particle) -> f64 {
    let progress = particle.age / particle.lifetime;
    if particle.is_still {
        let arc = progress * PI;
        return arc.sin();
    }
    let fade_start = 1.0 - FADE_SHARE;
    if progress < fade_start {
        return 1.0;
    }
    let fade_progress = (progress - fade_start) / FADE_SHARE;
    1.0 - fade_progress
}

fn draw_shape(pen: &Pen, particle: &Particle) {
    let size = particle.size;
    let half = size / 2.0;
    match particle.shape {
        ConfettiShape::Circle => pen.fill_circle(half),
        ConfettiShape::Ribbon => pen.fill_rect(-size, -half / 2.0, size * 2.0, half),
        ConfettiShape::Square => pen.fill_rect(-half, -half, size, size),
    }
}

fn draw_particle(pen: &Pen, particle: &Particle) {
    let fade = fade_of(particle);
    let turn = particle.flip.cos();
    pen.save();
    pen.set_alpha(particle.opacity * fade);
    pen.set_fill(&particle.color);
    pen.translate(particle.x, particle.y);
    pen.rotate(particle.rotation);
    pen.scale(1.0, turn);
    draw_shape(pen, particle);
    pen.restore();
}

/// Ages, moves and draws one piece, and tells whether it is still flying.
fn advance(particle: &mut Particle, pen: &Pen, elapsed: f64, steps: f64) -> bool {
    particle.age += elapsed;
    let is_done = particle.age >= particle.lifetime;
    if is_done {
        return false;
    }
    if !particle.is_still {
        move_particle(particle, steps);
    }
    draw_particle(pen, particle);
    true
}

/// Draws one frame at `time`, and tells whether pieces are still flying.
fn draw_frame(stage: &mut Stage, time: f64) -> bool {
    let since_last_frame = time - stage.last_time;
    let positive_gap = since_last_frame.max(0.0);
    let elapsed = positive_gap.min(MAX_STEP_MS);
    let steps = elapsed / FRAME_MS;
    stage.last_time = time;
    let width = f64::from(stage.canvas.width());
    let height = f64::from(stage.canvas.height());
    stage.pen.scale_to(1.0);
    stage.pen.clear_rect(width, height);
    stage.pen.scale_to(stage.pixel_ratio);
    let pen = &stage.pen;
    stage
        .particles
        .retain_mut(|particle| advance(particle, pen, elapsed, steps));
    !stage.particles.is_empty()
}

fn tick() {
    let taken = STAGE.take();
    let Some(mut stage) = taken else {
        return;
    };
    let now = clock_now();
    let is_flying = draw_frame(&mut stage, now);
    if !is_flying {
        remove_stage(stage);
        return;
    }
    STAGE.set(Some(stage));
    request_animation_frame(tick);
}

/// Adds the pieces to the stage on screen, or to a new one that starts
/// drawing.
fn add_to_stage(particles: Vec<Particle>) {
    let taken = STAGE.take();
    let is_new = taken.is_none();
    let stage = taken.or_else(create_stage);
    let Some(mut stage) = stage else {
        return;
    };
    stage.particles.extend(particles);
    STAGE.set(Some(stage));
    if is_new {
        request_animation_frame(tick);
    }
}

fn flying_particle(start: Point, options: &ConfettiOptions, colors: &[String]) -> Particle {
    let half_spread = options.spread / 2.0;
    let deviation = random_between(-half_spread, half_spread);
    let launch_degrees = options.angle + deviation;
    let launch = launch_degrees.to_radians();
    let speed_share = random_between(0.45, 1.0);
    let speed = options.velocity * speed_share;
    let lifetime_jitter = random_between(0.8, 1.1);
    let speed_x = launch.cos() * speed;
    let speed_y = -launch.sin() * speed;
    let base_size = random_between(5.0, 9.0);
    Particle {
        x: start.x,
        y: start.y,
        speed_x,
        speed_y,
        fall: options.gravity * 2.4,
        drift: options.drift,
        decay: options.decay,
        rotation: random_between(0.0, TAU),
        spin: random_between(-0.12, 0.12),
        flip: random_between(0.0, TAU),
        flip_speed: random_between(0.08, 0.2),
        wobble: random_between(0.0, TAU),
        wobble_speed: random_between(0.05, 0.12),
        size: base_size * options.scalar,
        color: color_from(colors),
        shape: shape_from(options.shapes),
        opacity: random_between(0.75, 1.0),
        age: 0.0,
        lifetime: options.duration * lifetime_jitter,
        is_still: false,
    }
}

fn still_particle(start: Point, options: &ConfettiOptions, colors: &[String]) -> Particle {
    let direction = random_between(0.0, TAU);
    let distance = random_between(8.0, STILL_SCATTER);
    let offset_x = direction.cos() * distance;
    let offset_y = direction.sin() * distance;
    let base_size = random_between(5.0, 8.0);
    Particle {
        x: start.x + offset_x,
        y: start.y + offset_y,
        speed_x: 0.0,
        speed_y: 0.0,
        fall: 0.0,
        drift: 0.0,
        decay: 1.0,
        rotation: random_between(0.0, TAU),
        spin: 0.0,
        flip: 0.0,
        flip_speed: 0.0,
        wobble: 0.0,
        wobble_speed: 0.0,
        size: base_size * options.scalar,
        color: color_from(colors),
        shape: shape_from(options.shapes),
        opacity: random_between(0.6, 0.9),
        age: 0.0,
        lifetime: STILL_LIFETIME_MS,
        is_still: true,
    }
}

fn create_particle(
    is_still: bool,
    start: Point,
    options: &ConfettiOptions,
    colors: &[String],
) -> Particle {
    if is_still {
        return still_particle(start, options, colors);
    }
    flying_particle(start, options, colors)
}

fn particle_count_of(options: &ConfettiOptions, is_still: bool) -> u32 {
    if is_still {
        let fewer = f64::from(options.particle_count) * STILL_SHARE;
        return fewer.round() as u32;
    }
    options.particle_count
}

/// Throws one burst of confetti from the centre of an element or of the
/// viewport. With reduced motion, a few pieces fade in place instead. Call
/// it in the browser, from an event or an effect.
pub fn confetti(options: ConfettiOptions) {
    let is_still = prefers_reduced_motion();
    let count = particle_count_of(&options, is_still);
    if count == 0 {
        return;
    }
    let colors: Vec<String> = options
        .colors
        .iter()
        .map(|color| resolve_color(color))
        .collect();
    let start = origin_point_of(options.origin.as_ref());
    let mut particles = Vec::new();
    for _ in 0..count {
        let particle = create_particle(is_still, start, &options, &colors);
        particles.push(particle);
    }
    add_to_stage(particles);
}

/// The options of a burst that starts from the element clicked, unless they
/// name another one.
fn options_from(event: &MouseEvent, options: ConfettiOptions) -> ConfettiOptions {
    let clicked = event.current_target();
    let element = clicked.and_then(|target| target.dyn_into::<Element>().ok());
    let origin = options.origin.or(element);
    ConfettiOptions { origin, ..options }
}

/// A button that throws a burst of confetti from its centre each time it is
/// clicked, after its own `on_click`. Its other attributes reach the button
/// through `attr:`.
#[component]
pub fn ConfettiButton(
    /// How the burst is thrown. Its `origin` is the button when left out.
    #[prop(optional)]
    options: ConfettiOptions,
    /// How the button is drawn.
    #[prop(into, optional)]
    variant: Signal<ButtonVariant>,
    /// How large the button is.
    #[prop(into, optional)]
    size: Signal<ButtonSize>,
    /// Classes for the button.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the button ignores the user.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Runs before the burst is thrown.
    #[prop(into, optional)]
    on_click: Option<Callback<MouseEvent>>,
    /// What the button shows.
    children: Children,
) -> impl IntoView {
    let options = StoredValue::new_local(options);
    let celebrate = move |event: MouseEvent| {
        let burst = options_from(&event, options.get_value());
        if let Some(on_click) = on_click {
            on_click.run(event);
        }
        confetti(burst);
    };

    view! {
        <Button variant=variant size=size class=class disabled=disabled on_click=celebrate>
            {children()}
        </Button>
    }
}

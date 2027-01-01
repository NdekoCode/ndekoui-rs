use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};

use gpui::{Bounds, ClickEvent, PathBuilder, Pixels, Point, Rgba, Size, canvas, point};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfettiShape {
    Square,
    Circle,
    Ribbon,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConfettiOptions {
    pub particle_count: u32,
    /// The name given to [`confetti_origin`]. Without one, the middle of the window.
    pub origin: Option<String>,
    pub angle: f64,
    pub spread: f64,
    pub velocity: f64,
    pub decay: f64,
    pub gravity: f64,
    pub drift: f64,
    pub duration: f64,
    pub colors: &'static [&'static str],
    pub shapes: &'static [ConfettiShape],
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

const FRAME_MS: f64 = 1000.0 / 60.0;

const MAX_STEP_MS: f64 = 50.0;

const FADE_SHARE: f64 = 0.35;

const STILL_LIFETIME_MS: f64 = 900.0;

const STILL_SCATTER: f64 = 80.0;

const STILL_SHARE: f64 = 0.4;

const CIRCLE_SIDES: u32 = 14;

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
    color: Hsla,
    shape: ConfettiShape,
    opacity: f64,
    age: f64,
    lifetime: f64,
    is_still: bool,
}

#[derive(Default)]
struct Stage {
    waiting: Vec<ConfettiOptions>,
    particles: Vec<Particle>,
    last_frame: Option<f64>,
}

thread_local! {
    static STAGE: RefCell<Stage> = RefCell::default();
    static ORIGINS: RefCell<HashMap<String, Point<Pixels>>> = RefCell::default();
    static BURSTS: Signal<u32> = Signal::new_detached(0);
    static RANDOM: Cell<u64> = const { Cell::new(0) };
}

/// A number from 0 to 1, by the xorshift method.
fn random() -> f64 {
    let mut state = RANDOM.get();
    if state == 0 {
        state = now_ms().to_bits() | 1;
    }
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    RANDOM.set(state);
    let kept = state >> 11;
    kept as f64 / (1_u64 << 53) as f64
}

fn random_between(min: f64, max: f64) -> f64 {
    let span = max - min;
    min + random() * span
}

fn pick_from<T: Copy>(items: &[T]) -> Option<T> {
    let place = random() * items.len() as f64;
    items.get(place as usize).copied()
}

fn token_color(token: &str) -> Option<Hsla> {
    let theme = theme();
    let color = match token {
        "primary" => theme.primary,
        "primary-ink" => theme.primary_ink,
        "foreground" => theme.foreground,
        "muted-foreground" => theme.muted_foreground,
        "destructive" => theme.destructive,
        "series-1" => theme.series_1,
        "series-2" => theme.series_2,
        "series-3" => theme.series_3,
        "series-4" => theme.series_4,
        "series-5" => theme.series_5,
        _ => return None,
    };
    Some(color)
}

fn resolve_color(color: &str) -> Hsla {
    let color = color.trim();
    let token = color.strip_prefix("var(--");
    let token = token.and_then(|token| token.strip_suffix(')'));
    if let Some(token) = token {
        return token_color(token).unwrap_or(theme().foreground);
    }
    let written = Rgba::try_from(color);
    written.map_or(theme().foreground, Hsla::from)
}

fn flying_particle(start: (f64, f64), options: &ConfettiOptions) -> Option<Particle> {
    let half_spread = options.spread / 2.0;
    let deviation = random_between(-half_spread, half_spread);
    let launch_degrees = options.angle + deviation;
    let launch = launch_degrees.to_radians();
    let speed = options.velocity * random_between(0.45, 1.0);
    let color = pick_from(options.colors)?;
    Some(Particle {
        x: start.0,
        y: start.1,
        speed_x: launch.cos() * speed,
        speed_y: -launch.sin() * speed,
        fall: options.gravity * 2.4,
        drift: options.drift,
        decay: options.decay,
        rotation: random_between(0.0, TAU),
        spin: random_between(-0.12, 0.12),
        flip: random_between(0.0, TAU),
        flip_speed: random_between(0.08, 0.2),
        wobble: random_between(0.0, TAU),
        wobble_speed: random_between(0.05, 0.12),
        size: random_between(5.0, 9.0) * options.scalar,
        color: resolve_color(color),
        shape: pick_from(options.shapes)?,
        opacity: random_between(0.75, 1.0),
        age: 0.0,
        lifetime: options.duration * random_between(0.8, 1.1),
        is_still: false,
    })
}

fn still_particle(start: (f64, f64), options: &ConfettiOptions) -> Option<Particle> {
    let direction = random_between(0.0, TAU);
    let distance = random_between(8.0, STILL_SCATTER);
    let color = pick_from(options.colors)?;
    Some(Particle {
        x: start.0 + direction.cos() * distance,
        y: start.1 + direction.sin() * distance,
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
        size: random_between(5.0, 8.0) * options.scalar,
        color: resolve_color(color),
        shape: pick_from(options.shapes)?,
        opacity: random_between(0.6, 0.9),
        age: 0.0,
        lifetime: STILL_LIFETIME_MS,
        is_still: true,
    })
}

fn particle_count_of(options: &ConfettiOptions, is_still: bool) -> u32 {
    if is_still {
        let fewer = f64::from(options.particle_count) * STILL_SHARE;
        return fewer.round() as u32;
    }
    options.particle_count
}

fn origin_point_of(origin: Option<&str>, window_size: Size<Pixels>) -> Option<(f64, f64)> {
    let Some(origin) = origin else {
        let x = f64::from(window_size.width) / 2.0;
        let y = f64::from(window_size.height) / 2.0;
        return Some((x, y));
    };
    let place = ORIGINS.with_borrow(|origins| origins.get(origin).copied())?;
    Some((f64::from(place.x), f64::from(place.y)))
}

fn burst(options: &ConfettiOptions, is_still: bool, window_size: Size<Pixels>) -> Vec<Particle> {
    let start = origin_point_of(options.origin.as_deref(), window_size);
    let Some(start) = start else {
        return Vec::new();
    };
    let count = particle_count_of(options, is_still);
    let particles = (0..count).filter_map(|_| {
        if is_still {
            return still_particle(start, options);
        }
        flying_particle(start, options)
    });
    particles.collect()
}

fn move_particle(particle: &mut Particle, steps: f64) {
    let decay_over_steps = particle.decay.powf(steps);
    particle.speed_x *= decay_over_steps;
    particle.speed_y *= decay_over_steps;
    particle.wobble += particle.wobble_speed * steps;
    particle.flip += particle.flip_speed * steps;
    particle.rotation += particle.spin * steps;
    let sway = particle.wobble.sin() * 0.6;
    let speed_x = particle.speed_x + particle.drift + sway;
    let speed_y = particle.speed_y + particle.fall;
    particle.x += speed_x * steps;
    particle.y += speed_y * steps;
}

fn fade_of(particle: &Particle) -> f64 {
    let progress = particle.age / particle.lifetime;
    if particle.is_still {
        return (progress * PI).sin();
    }
    let fade_start = 1.0 - FADE_SHARE;
    if progress < fade_start {
        return 1.0;
    }
    let fade_progress = (progress - fade_start) / FADE_SHARE;
    1.0 - fade_progress
}

fn box_corners(half_width: f64, half_height: f64) -> Vec<(f64, f64)> {
    vec![
        (-half_width, -half_height),
        (half_width, -half_height),
        (half_width, half_height),
        (-half_width, half_height),
    ]
}

fn circle_corners(radius: f64) -> Vec<(f64, f64)> {
    let sides = 0..CIRCLE_SIDES;
    let corners = sides.map(|side| {
        let turn = f64::from(side) / f64::from(CIRCLE_SIDES) * TAU;
        (turn.cos() * radius, turn.sin() * radius)
    });
    corners.collect()
}

fn corners_of(particle: &Particle) -> Vec<(f64, f64)> {
    let half = particle.size / 2.0;
    match particle.shape {
        ConfettiShape::Square => box_corners(half, half),
        ConfettiShape::Circle => circle_corners(half),
        ConfettiShape::Ribbon => box_corners(particle.size, half / 2.0),
    }
}

/// A piece flips over by getting thinner, then turns.
fn placed_corner(particle: &Particle, corner: (f64, f64)) -> Point<Pixels> {
    let (across, down) = corner;
    let down = down * particle.flip.cos();
    let cos = particle.rotation.cos();
    let sin = particle.rotation.sin();
    let x = particle.x + across * cos - down * sin;
    let y = particle.y + across * sin + down * cos;
    point(px(x as f32), px(y as f32))
}

fn paint_particle(particle: &Particle, window: &mut Window) {
    let corners = corners_of(particle).into_iter();
    let corners: Vec<Point<Pixels>> = corners
        .map(|corner| placed_corner(particle, corner))
        .collect();
    let mut shape = PathBuilder::fill();
    shape.add_polygon(&corners, true);
    let Ok(shape) = shape.build() else {
        return;
    };
    let opacity = particle.opacity * fade_of(particle);
    window.paint_path(shape, particle.color.opacity(opacity as f32));
}

fn advance(stage: &mut Stage, is_still: bool, window_size: Size<Pixels>) {
    let waiting = std::mem::take(&mut stage.waiting);
    for options in waiting {
        let particles = burst(&options, is_still, window_size);
        stage.particles.extend(particles);
    }
    let now = now_ms();
    let last = stage.last_frame.unwrap_or(now);
    let elapsed = (now - last).clamp(0.0, MAX_STEP_MS);
    let steps = elapsed / FRAME_MS;
    for particle in &mut stage.particles {
        particle.age += elapsed;
        if !particle.is_still {
            move_particle(particle, steps);
        }
    }
    stage
        .particles
        .retain(|particle| particle.age < particle.lifetime);
    stage.last_frame = Some(now);
    if stage.particles.is_empty() {
        stage.last_frame = None;
    }
}

fn paint_stage(is_still: bool, window: &mut Window) {
    let window_size = window.viewport_size();
    STAGE.with_borrow_mut(|stage| {
        advance(stage, is_still, window_size);
        for particle in &stage.particles {
            paint_particle(particle, window);
        }
        let is_running = !stage.particles.is_empty();
        if is_running {
            window.request_animation_frame();
        }
    });
}

pub fn confetti(options: ConfettiOptions) {
    let is_empty = options.particle_count == 0;
    if is_empty {
        return;
    }
    STAGE.with_borrow_mut(|stage| stage.waiting.push(options));
    BURSTS.with(|bursts| bursts.with_mut(|count| *count += 1));
}

/// A child that names the middle of its parent, for [`ConfettiOptions::origin`].
pub fn confetti_origin(name: impl Into<String>) -> impl IntoElement {
    let name = name.into();
    let measure = move |bounds: Bounds<Pixels>, _: &mut Window, _: &mut App| {
        ORIGINS.with_borrow_mut(|origins| {
            origins.insert(name, bounds.center());
        });
    };
    canvas(measure, |_, (), _, _| {}).absolute().inset_0()
}

/// Where the pieces are painted. A window that throws confetti holds one, as the last child of
/// its root.
pub struct ConfettiStage {
    key: Key,
}

component!(ConfettiStage);
ndekoui_gpui::default_new!(ConfettiStage);

impl ConfettiStage {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ConfettiStage {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_still = use_prefers_reduced_motion(cx);
        let pieces = canvas(
            |_, _, _| {},
            move |_, (), window, _cx| paint_stage(is_still, window),
        );
        pieces.absolute().inset_0().size_full()
    }
}

pub struct ConfettiButton {
    key: Key,
    options: ConfettiOptions,
    variant: ButtonVariant,
    size: ButtonSize,
    look: Look,
    disabled: bool,
    on_click: Option<Callback<ClickEvent>>,
    children: Vec<AnyElement>,
}

component!(ConfettiButton);
ndekoui_gpui::default_new!(ConfettiButton);

impl ConfettiButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            options: ConfettiOptions::default(),
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
            look: Look::new(),
            disabled: false,
            on_click: None,
            children: Vec::new(),
        }
    }

    pub fn options(mut self, options: ConfettiOptions) -> Self {
        self.options = options;
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(mut self, on_click: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_click = Some(Callback::new(on_click));
        self
    }
}

impl ParentElement for ConfettiButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ConfettiButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let own_name = use_id(window, cx);
        let origin = confetti_origin(own_name.clone());
        let options = self.options;
        let on_click = self.on_click;
        let celebrate = move |event: ClickEvent| {
            if let Some(on_click) = &on_click {
                on_click.call(event);
            }
            let options = options.clone();
            let origin = options.origin.or(Some(own_name.clone()));
            confetti(ConfettiOptions { origin, ..options });
        };
        Button::new()
            .variant(self.variant)
            .size(self.size)
            .look(self.look)
            .disabled(self.disabled)
            .on_click(celebrate)
            .child(origin)
            .children(self.children)
    }
}

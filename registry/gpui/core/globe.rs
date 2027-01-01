use gpui::{
    Bounds, CursorStyle, DevicePixels, FocusHandle, Hitbox, HitboxBehavior, KeyDownEvent,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, PathBuilder, Pixels, Point, Role, SvgSize,
    TransformationMatrix, canvas, point, size,
};
use ndekoui_gpui::globe::{
    DIFFUSE, DOT_MAP, FRAME_CAP_MS, GlobeColors, GlobeMotion, MAP_BRIGHTNESS, Rgb, colors_of,
    nudge_of, radians_of,
};
use ndekoui_gpui::look::{Curve, Moves};
use ndekoui_gpui::paint::{hex, picture};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

pub type GlobeLocation = (f64, f64);

#[derive(Clone, Debug, PartialEq)]
pub struct GlobeMarker {
    pub location: GlobeLocation,
    pub size: Option<f64>,
    pub label: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlobeArc {
    pub from: GlobeLocation,
    pub to: GlobeLocation,
}

const DEFAULT_MARKER_SIZE: f64 = 0.05;

const DEFAULT_TURN_DURATION: f64 = 40.0;

const DEFAULT_TILT: f64 = 15.0;

const DEFAULT_DOTS: f64 = 16000.0;

const HINT: &str = "Drag the globe or use the arrow keys to turn it.";

/// The mouse is the only pointer GPUI reports.
const POINTER: i32 = 0;

const REVEAL_MS: u64 = 600;

const SPHERE_RADIUS: f32 = 0.8;

const DOT_RADIUS: f32 = 0.008;

const GOLDEN_SHARE: f64 = 0.618_034;

/// Dots this close to the rim are too thin to be seen.
const RIM: f32 = 0.06;

const ARC_LIFT: f32 = 1.05;

const ARC_WIDTH: f32 = 0.006;

const ARC_STEPS: usize = 32;

const SHADE_STOPS: usize = 24;

const HALO_REACH: f32 = 0.2;

const HALO_STOPS: usize = 12;

const MAP_COLUMNS: usize = 256;

const MAP_ROWS: usize = 128;

const DOT_PATH: &str = "ndekoui-globe-dot";

const DOT_DRAWING: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2 2" width="2" height="2"><defs><radialGradient id="a" gradientUnits="userSpaceOnUse" cx="1" cy="1" r="1"><stop offset="0"/><stop offset=".25" stop-opacity=".844"/><stop offset=".5" stop-opacity=".5"/><stop offset=".75" stop-opacity=".156"/><stop offset="1" stop-opacity="0"/></radialGradient></defs><circle cx="1" cy="1" r="1" fill="url(#a)"/></svg>"##;

const DISC_PATH: &str = "ndekoui-globe-disc";

const DISC_DRAWING: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2 2" width="2" height="2"><circle cx="1" cy="1" r=".94"/></svg>"##;

type Direction = [f32; 3];

fn root_look() -> Look {
    Look::new().relative().w_full().max_w(px(600.0))
}

/// In a box of its own: with a largest width on the same box, the one around it would be as high
/// as the whole width.
fn square_look() -> Look {
    Look::new().relative().w_full().aspect_square()
}

fn host_look() -> Look {
    Look::new()
        .size_full()
        .rounded_full()
        .cursor(CursorStyle::OpenHand)
        .focus_visible(|look| look.outline(px(2.0), theme().ring).outline_offset(px(2.0)))
        .active(|look| look.cursor(CursorStyle::ClosedHand))
}

fn reveal_look(is_revealed: bool) -> Look {
    let look =
        Look::new()
            .absolute()
            .inset_0()
            .transition(Moves::OPACITY, REVEAL_MS, Curve::OutStrong);
    if is_revealed {
        return look.opacity(1.0);
    }
    look.opacity(0.0)
}

fn rgb_of(color: Hsla) -> Rgb {
    let color = gpui::Rgba::from(color);
    let red = f64::from(color.r);
    let green = f64::from(color.g);
    let blue = f64::from(color.b);
    [red, green, blue]
}

fn hsla_of(color: Rgb) -> Hsla {
    let [red, green, blue] = color.map(|channel| channel as f32);
    let color = gpui::Rgba {
        r: red,
        g: green,
        b: blue,
        a: 1.0,
    };
    Hsla::from(color)
}

fn theme_colors() -> GlobeColors {
    let theme = theme();
    let background = rgb_of(theme.background);
    let foreground = rgb_of(theme.foreground);
    let card = rgb_of(theme.card);
    let primary = rgb_of(theme.primary);
    colors_of(background, foreground, card, primary)
}

fn body_share_of(colors: &GlobeColors, height: f64) -> f64 {
    let is_dark = colors.dark > 0.5;
    if is_dark {
        return 0.1;
    }
    height.powf(0.4) + 0.1
}

fn shade_of(colors: &GlobeColors, height: f64) -> Rgb {
    let body = body_share_of(colors, height);
    let rim = (1.0 - height).powi(4);
    let mut shade = [0.0; 3];
    for (channel, value) in shade.iter_mut().enumerate() {
        let lit = colors.base[channel] * body;
        let glow = colors.glow[channel] * rim;
        let sum = lit + glow;
        *value = sum.min(1.0);
    }
    shade
}

fn sphere_stops(colors: &GlobeColors) -> String {
    let mut stops = String::new();
    for step in 0..=SHADE_STOPS {
        let share = step as f64 / SHADE_STOPS as f64;
        let squared = 1.0 - share * share;
        let height = squared.max(0.0).sqrt();
        let shade = hsla_of(shade_of(colors, height));
        let color = hex(shade);
        stops.push_str(&format!(r#"<stop offset="{share}" stop-color="{color}"/>"#));
    }
    stops
}

fn smooth(from: f32, to: f32, value: f32) -> f32 {
    let share = (value - from) / (to - from);
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

fn halo_strength(distance: f32) -> f32 {
    let beyond = distance * distance - SPHERE_RADIUS * SPHERE_RADIUS;
    if beyond <= 0.0 {
        return 1.0;
    }
    let ratio = (HALO_REACH / beyond).sqrt();
    smooth(0.5, 1.0, ratio / (ratio + 1.0))
}

fn halo_edge() -> f32 {
    let squared = SPHERE_RADIUS * SPHERE_RADIUS + HALO_REACH;
    squared.sqrt()
}

fn halo_stops() -> String {
    let edge = halo_edge();
    let start = SPHERE_RADIUS / edge;
    let mut stops = String::new();
    for step in 0..=HALO_STOPS {
        let share = step as f32 / HALO_STOPS as f32;
        let offset = start + (1.0 - start) * share;
        let strength = halo_strength(offset * edge);
        stops.push_str(&format!(
            r##"<stop offset="{offset}" stop-color="#fff" stop-opacity="{strength}"/>"##
        ));
    }
    stops
}

/// The ball without its map: it does not change while the globe turns.
fn ball_drawing(colors: &GlobeColors, scale: f64, offset: (f64, f64)) -> String {
    let across = offset.0 * 2.0;
    let down = offset.1 * 2.0;
    let sphere = sphere_stops(colors);
    let halo = halo_stops();
    let halo = halo.replace("#fff", &hex(hsla_of(colors.glow)));
    let edge = halo_edge();
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-1 -1 2 2" width="600" height="600"><defs><radialGradient id="s" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="{SPHERE_RADIUS}">{sphere}</radialGradient><radialGradient id="h" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="{edge}">{halo}</radialGradient></defs><g transform="translate({across} {down}) scale({scale})"><circle r="{edge}" fill="url(#h)"/><circle r="{SPHERE_RADIUS}" fill="url(#s)"/></g></svg>"##
    )
}

fn direction_of(location: GlobeLocation) -> Direction {
    let (latitude, longitude) = location;
    let latitude_angle = radians_of(latitude);
    let longitude_angle = radians_of(longitude - 180.0);
    let ring = latitude_angle.cos();
    let x = -ring * longitude_angle.cos();
    let y = latitude_angle.sin();
    let z = ring * longitude_angle.sin();
    [x as f32, y as f32, z as f32]
}

fn is_land(map: &[u8], direction: [f64; 3]) -> bool {
    let [x, y, z] = direction;
    let latitude = y.asin();
    let level = latitude.cos().max(f64::EPSILON);
    let turned = (-x / level).clamp(-1.0, 1.0);
    let mut longitude = turned.acos();
    if z < 0.0 {
        longitude = -longitude;
    }
    let across = longitude / std::f64::consts::TAU;
    let across = across.rem_euclid(1.0);
    let down = 0.5 - latitude / std::f64::consts::PI;
    let column = (across * MAP_COLUMNS as f64) as usize;
    let row = (down * MAP_ROWS as f64) as usize;
    let column = column.min(MAP_COLUMNS - 1);
    let row = row.min(MAP_ROWS - 1);
    let index = (row * MAP_COLUMNS + column) * 4;
    map.get(index).is_some_and(|channel| *channel > 127)
}

/// Points spread evenly over the ball, on land only.
fn land_dots(map: &[u8], count: f64) -> Vec<Direction> {
    let total = count.max(1.0) as usize;
    let mut dots = Vec::new();
    for index in 0..total {
        let place = index as f64;
        let y = 1.0 - 2.0 * place / count;
        let ring = (1.0 - y * y).max(0.0).sqrt();
        let turn = (place * GOLDEN_SHARE).fract() * std::f64::consts::TAU;
        let x = turn.cos() * ring;
        let z = turn.sin() * ring;
        if is_land(map, [x, y, z]) {
            dots.push([x as f32, y as f32, z as f32]);
        }
    }
    dots
}

fn map_drawing() -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{MAP_COLUMNS}" height="{MAP_ROWS}"><image width="{MAP_COLUMNS}" height="{MAP_ROWS}" xlink:href="{DOT_MAP}"/></svg>"#
    )
}

fn read_dots(count: f64, cx: &App) -> Vec<Direction> {
    let renderer = cx.svg_renderer();
    let drawing = map_drawing();
    let Ok(parsed) = renderer.parse_svg(drawing.as_bytes()) else {
        return Vec::new();
    };
    let map_size = size(
        DevicePixels(MAP_COLUMNS as i32),
        DevicePixels(MAP_ROWS as i32),
    );
    let drawn = renderer.render_parsed(&parsed, SvgSize::ExactSize(map_size));
    let Ok(drawn) = drawn else {
        return Vec::new();
    };
    let Some(map) = drawn.as_bytes(0) else {
        return Vec::new();
    };
    land_dots(map, count)
}

/// The two turns of the globe, kept as numbers for one frame.
#[derive(Clone, Copy)]
struct Turn {
    phi_cos: f32,
    phi_sin: f32,
    theta_cos: f32,
    theta_sin: f32,
}

impl Turn {
    fn new(phi: f64, theta: f64) -> Self {
        Self {
            phi_cos: phi.cos() as f32,
            phi_sin: phi.sin() as f32,
            theta_cos: theta.cos() as f32,
            theta_sin: theta.sin() as f32,
        }
    }

    fn apply(&self, [x, y, z]: Direction) -> Direction {
        let across = self.phi_cos * x + self.phi_sin * z;
        let away = self.phi_cos * z - self.phi_sin * x;
        let up = self.theta_cos * y - self.theta_sin * away;
        let near = self.theta_sin * y + self.theta_cos * away;
        [across, up, near]
    }
}

#[derive(Clone, Copy)]
struct Stage {
    center: Point<Pixels>,
    unit: Pixels,
    turn: Turn,
}

impl Stage {
    fn place(&self, [x, y, _]: Direction) -> Point<Pixels> {
        point(self.center.x + self.unit * x, self.center.y - self.unit * y)
    }
}

fn is_hidden([x, y, z]: Direction) -> bool {
    let is_behind = z < 0.0;
    let distance = x.hypot(y);
    is_behind && distance < SPHERE_RADIUS
}

#[derive(Clone, Copy)]
struct Stamp {
    path: &'static str,
    drawing: &'static str,
    radius: Pixels,
    color: Hsla,
}

/// Seen from the side, a dot is flat in the direction of the rim.
fn flattened([x, y, z]: Direction) -> [[f32; 2]; 2] {
    let distance = x.hypot(y);
    if distance < 0.01 {
        return [[1.0, 0.0], [0.0, 1.0]];
    }
    let across = x / distance;
    let down = -y / distance;
    let loss = z - 1.0;
    let shared = loss * across * down;
    [
        [1.0 + loss * across * across, shared],
        [shared, 1.0 + loss * down * down],
    ]
}

/// GPUI puts a drawing on whole pixels: the matrix gives the rest of the way.
fn stamp_at(
    stamp: Stamp,
    place: Point<Pixels>,
    shape: [[f32; 2]; 2],
    window: &mut Window,
    cx: &App,
) {
    let density = window.scale_factor();
    let exact = f32::from(stamp.radius) * density;
    let half = exact.ceil().max(1.0);
    let growth = exact / half;
    let wanted_x = f32::from(place.x) * density;
    let wanted_y = f32::from(place.y) * density;
    let near_x = wanted_x.round();
    let near_y = wanted_y.round();
    let origin = point(px((near_x - half) / density), px((near_y - half) / density));
    let side = px(half * 2.0 / density);
    let bounds = Bounds::new(origin, size(side, side));
    let shape = shape.map(|row| row.map(|value| value * growth));
    let [[a, b], [c, d]] = shape;
    let translation = [
        wanted_x - a * near_x - b * near_y,
        wanted_y - c * near_x - d * near_y,
    ];
    let matrix = TransformationMatrix {
        rotation_scale: shape,
        translation,
    };
    let painted = window.paint_svg(
        bounds,
        SharedString::from(stamp.path),
        Some(stamp.drawing.as_bytes()),
        matrix,
        stamp.color,
        cx,
    );
    debug_assert!(painted.is_ok());
}

fn dot_color(colors: &GlobeColors) -> Hsla {
    let is_dark = colors.dark > 0.5;
    if is_dark {
        return hsla_of(colors.base);
    }
    gpui::black()
}

fn paint_dots(
    dots: &[Direction],
    stage: Stage,
    colors: &GlobeColors,
    window: &mut Window,
    cx: &App,
) {
    let stamp = Stamp {
        path: DOT_PATH,
        drawing: DOT_DRAWING,
        radius: stage.unit * (SPHERE_RADIUS * DOT_RADIUS),
        color: dot_color(colors),
    };
    window.paint_layer(|window| {
        for dot in dots {
            let turned = stage.turn.apply(*dot);
            let height = turned[2];
            if height < RIM {
                continue;
            }
            let strength = height.powf(DIFFUSE as f32) * MAP_BRIGHTNESS as f32;
            let place = stage.place(turned.map(|value| value * SPHERE_RADIUS));
            let lit = Stamp {
                color: stamp.color.opacity(strength),
                ..stamp
            };
            stamp_at(lit, place, flattened(turned), window, cx);
        }
    });
}

fn arc_top(from: Direction, to: Direction) -> Direction {
    let x = from[0] + to[0];
    let y = from[1] + to[1];
    let z = from[2] + to[2];
    let length = (x * x + y * y + z * z).sqrt();
    if length < 0.001 {
        return [0.0, ARC_LIFT, 0.0];
    }
    let growth = ARC_LIFT / length;
    [x * growth, y * growth, z * growth]
}

fn arc_point(from: Direction, top: Direction, to: Direction, share: f32) -> Direction {
    let left = 1.0 - share;
    let from_share = left * left * SPHERE_RADIUS;
    let top_share = 2.0 * left * share;
    let to_share = share * share * SPHERE_RADIUS;
    let mut place = [0.0; 3];
    for (axis, value) in place.iter_mut().enumerate() {
        let start = from[axis] * from_share;
        let middle = top[axis] * top_share;
        let end = to[axis] * to_share;
        *value = start + middle + end;
    }
    place
}

fn paint_arc(arc: &GlobeArc, stage: Stage, color: Hsla, window: &mut Window) {
    let from = direction_of(arc.from);
    let to = direction_of(arc.to);
    let top = arc_top(from, to);
    let mut line = PathBuilder::stroke(stage.unit * ARC_WIDTH);
    let mut is_drawing = false;
    for step in 0..=ARC_STEPS {
        let share = step as f32 / ARC_STEPS as f32;
        let turned = stage.turn.apply(arc_point(from, top, to, share));
        if is_hidden(turned) {
            is_drawing = false;
            continue;
        }
        let place = stage.place(turned);
        if is_drawing {
            line.line_to(place);
        } else {
            line.move_to(place);
        }
        is_drawing = true;
    }
    if let Ok(line) = line.build() {
        window.paint_path(line, color);
    }
}

fn paint_markers(
    markers: &[(Direction, f32)],
    stage: Stage,
    color: Hsla,
    window: &mut Window,
    cx: &App,
) {
    window.paint_layer(|window| {
        for (direction, marker_size) in markers {
            let turned = stage.turn.apply(*direction);
            let turned = turned.map(|value| value * SPHERE_RADIUS);
            if is_hidden(turned) {
                continue;
            }
            let stamp = Stamp {
                path: DISC_PATH,
                drawing: DISC_DRAWING,
                radius: stage.unit * (*marker_size * 0.5),
                color,
            };
            let shape = [[1.0, 0.0], [0.0, 1.0]];
            stamp_at(stamp, stage.place(turned), shape, window, cx);
        }
    });
}

#[derive(Default)]
struct Dots {
    count: f64,
    places: Vec<Direction>,
}

#[derive(Clone, Copy)]
struct Globes {
    motion: CopyValue<GlobeMotion>,
    dots: CopyValue<Dots>,
    last_frame: CopyValue<Option<f64>>,
    is_revealed: Signal<bool>,
}

struct Scene {
    markers: Vec<(Direction, f32)>,
    arcs: Vec<GlobeArc>,
    colors: GlobeColors,
    scale: f64,
    offset: (f64, f64),
    dots: f64,
}

fn scene_marker_of(marker: &GlobeMarker, marker_size: f64) -> (Direction, f32) {
    let direction = direction_of(marker.location);
    let size = marker.size.unwrap_or(marker_size);
    (direction, size as f32)
}

fn stage_of(bounds: Bounds<Pixels>, scene: &Scene, motion: &GlobeMotion) -> Stage {
    let middle = bounds.center();
    let across = bounds.size.width * scene.offset.0 as f32;
    let down = bounds.size.height * scene.offset.1 as f32;
    Stage {
        center: point(middle.x + across, middle.y + down),
        unit: bounds.size.width * (scene.scale as f32 / 2.0),
        turn: Turn::new(motion.phi(), motion.theta()),
    }
}

/// Moves the globe on, and asks for another frame while it has somewhere to go.
fn advance(globes: Globes, bounds: Bounds<Pixels>, window: &mut Window) {
    let is_seen = window.content_mask().bounds.intersects(&bounds);
    if !is_seen {
        globes.last_frame.set(None);
        return;
    }
    let now = now_ms();
    let last = globes.last_frame.get().unwrap_or(now);
    let elapsed = (now - last).clamp(0.0, FRAME_CAP_MS);
    let is_ready = globes.motion.with_mut(|motion| motion.advance(elapsed));
    let was_revealed = *globes.is_revealed.peek();
    if is_ready && !was_revealed {
        globes.is_revealed.set(true);
    }
    let keeps_going = globes.motion.peek().should_keep_rendering();
    if keeps_going {
        globes.last_frame.set(Some(now));
        window.request_animation_frame();
        return;
    }
    globes.last_frame.set(None);
}

fn fill_dots(globes: Globes, count: f64, cx: &App) {
    let has_dots = globes.dots.peek().count == count;
    if has_dots {
        return;
    }
    let places = read_dots(count, cx);
    globes.dots.set(Dots { count, places });
}

fn follow_pointer(globes: Globes, hitbox: Hitbox, width: Pixels, window: &mut Window) {
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, _cx| {
        let is_left = event.button == MouseButton::Left;
        let is_here = phase.bubble() && hitbox.is_hovered(window);
        let takes_it = is_left && is_here;
        if !takes_it {
            return;
        }
        let x = f64::from(event.position.x);
        let y = f64::from(event.position.y);
        globes
            .motion
            .with_mut(|motion| motion.grab(POINTER, x, y, now_ms()));
    });
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _cx| {
        if !phase.bubble() {
            return;
        }
        let x = f64::from(event.position.x);
        let y = f64::from(event.position.y);
        let width = f64::from(width).max(1.0);
        let has_moved = globes
            .motion
            .with_mut(|motion| motion.drag(POINTER, x, y, now_ms(), width));
        if has_moved {
            window.refresh();
        }
    });
    window.on_mouse_event(move |_: &MouseUpEvent, phase, window, _cx| {
        if !phase.bubble() {
            return;
        }
        let has_let_go = globes
            .motion
            .with_mut(|motion| motion.release(POINTER, now_ms()));
        if has_let_go {
            window.refresh();
        }
    });
}

fn paint_scene(
    globes: Globes,
    scene: &Scene,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &App,
) {
    let stage = stage_of(bounds, scene, &globes.motion.peek());
    paint_dots(&globes.dots.peek().places, stage, &scene.colors, window, cx);
    let arc_color = hsla_of(scene.colors.arc);
    for arc in &scene.arcs {
        paint_arc(arc, stage, arc_color, window);
    }
    let marker_color = hsla_of(scene.colors.marker);
    paint_markers(&scene.markers, stage, marker_color, window, cx);
}

fn web_key_of(key: &str) -> &'static str {
    match key {
        "left" => "ArrowLeft",
        "right" => "ArrowRight",
        "up" => "ArrowUp",
        "down" => "ArrowDown",
        _ => "",
    }
}

fn turn_with_keys(globes: Globes, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
    let key = web_key_of(&event.keystroke.key);
    let Some((delta_phi, delta_theta)) = nudge_of(key) else {
        return;
    };
    cx.stop_propagation();
    globes
        .motion
        .with_mut(|motion| motion.nudge(delta_phi, delta_theta));
    window.refresh();
}

fn described(markers: &[GlobeMarker]) -> SharedString {
    let labels: Vec<&str> = markers
        .iter()
        .filter_map(|marker| marker.label.as_deref())
        .filter(|label| !label.is_empty())
        .collect();
    if labels.is_empty() {
        return SharedString::from(HINT);
    }
    let labels = labels.join(", ");
    SharedString::from(format!("{HINT} {labels}"))
}

fn focus_handle(window: &mut Window, cx: &mut App) -> FocusHandle {
    let kept = window.use_keyed_state("globe-focus", cx, |_, cx| cx.focus_handle().tab_stop(true));
    kept.read(cx).clone()
}

pub struct Globe {
    key: Key,
    markers: Vec<GlobeMarker>,
    arcs: Vec<GlobeArc>,
    focus: Option<GlobeLocation>,
    auto_rotate: bool,
    turn_duration: f64,
    tilt: f64,
    scale: f64,
    offset: (f64, f64),
    dots: f64,
    marker_size: f64,
    label: SharedString,
    look: Look,
}

component!(Globe);
ndekoui_gpui::default_new!(Globe);

impl Globe {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            markers: Vec::new(),
            arcs: Vec::new(),
            focus: None,
            auto_rotate: true,
            turn_duration: DEFAULT_TURN_DURATION,
            tilt: DEFAULT_TILT,
            scale: 1.0,
            offset: (0.0, 0.0),
            dots: DEFAULT_DOTS,
            marker_size: DEFAULT_MARKER_SIZE,
            label: SharedString::from("Globe"),
            look: Look::new(),
        }
    }

    pub fn markers(mut self, markers: Vec<GlobeMarker>) -> Self {
        self.markers = markers;
        self
    }

    pub fn arcs(mut self, arcs: Vec<GlobeArc>) -> Self {
        self.arcs = arcs;
        self
    }

    pub fn focus(mut self, focus: impl Into<Option<GlobeLocation>>) -> Self {
        self.focus = focus.into();
        self
    }

    pub fn auto_rotate(mut self, auto_rotate: bool) -> Self {
        self.auto_rotate = auto_rotate;
        self
    }

    pub fn turn_duration(mut self, turn_duration: f64) -> Self {
        self.turn_duration = turn_duration;
        self
    }

    pub fn tilt(mut self, tilt: f64) -> Self {
        self.tilt = tilt;
        self
    }

    pub fn scale(mut self, scale: f64) -> Self {
        self.scale = scale;
        self
    }

    pub fn offset(mut self, offset: (f64, f64)) -> Self {
        self.offset = offset;
        self
    }

    pub fn dots(mut self, dots: f64) -> Self {
        self.dots = dots;
        self
    }

    pub fn marker_size(mut self, marker_size: f64) -> Self {
        self.marker_size = marker_size;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Globe {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reduced_motion = prefers_reduced_motion(cx);
        let handle = focus_handle(window, cx);
        let tilt = radians_of(self.tilt);
        let motion = use_hook(window, cx, || CopyValue::new(GlobeMotion::new(tilt)));
        let dots = use_hook(window, cx, || CopyValue::new(Dots::default()));
        let last_frame = use_hook(window, cx, || CopyValue::new(None::<f64>));
        let told_focus = use_hook(window, cx, || CopyValue::new(None::<GlobeLocation>));
        let is_revealed = use_signal(window, cx, || false);
        let globes = Globes {
            motion,
            dots,
            last_frame,
            is_revealed,
        };

        let is_focused = handle.is_focused(window);
        let is_held = is_focused && window.last_input_was_keyboard();
        let has_new_focus = *told_focus.peek() != self.focus;
        let focus = self.focus;
        let auto_rotate = self.auto_rotate;
        let turn_duration = self.turn_duration;
        motion.with_mut(|motion| {
            motion.configure(auto_rotate, turn_duration, reduced_motion);
            motion.hold(is_held);
            if has_new_focus {
                motion.focus(focus);
            }
        });
        told_focus.set(focus);

        let marker_size = self.marker_size;
        let markers = self.markers.iter();
        let scene = Scene {
            markers: markers
                .map(|marker| scene_marker_of(marker, marker_size))
                .collect(),
            arcs: self.arcs,
            colors: theme_colors(),
            scale: self.scale,
            offset: self.offset,
            dots: self.dots,
        };
        let ball = ball_drawing(&scene.colors, self.scale, self.offset);
        let wanted_dots = scene.dots;
        let map = canvas(
            move |bounds, window, cx| {
                fill_dots(globes, wanted_dots, cx);
                advance(globes, bounds, window);
                window.insert_hitbox(bounds, HitboxBehavior::Normal)
            },
            move |bounds, hitbox, window, cx| {
                follow_pointer(globes, hitbox, bounds.size.width, window);
                paint_scene(globes, &scene, bounds, window, cx);
            },
        );
        let drawn = div()
            .look(reveal_look(is_revealed.get()))
            .child(picture(move |_, _| ball.clone()))
            .child(map.absolute().inset_0().size_full());
        let host = div()
            .id("globe")
            .track_focus(&handle)
            .role(Role::Group)
            .aria_label(self.label)
            .aria_description(described(&self.markers))
            .on_key_down(move |event, window, cx| turn_with_keys(globes, event, window, cx))
            .look(host_look())
            .child(drawn);
        let square = div().look(square_look()).child(host);
        div().look(cn([root_look(), self.look])).child(square)
    }
}

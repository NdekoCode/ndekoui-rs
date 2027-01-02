use std::f64::consts::{FRAC_1_SQRT_2, TAU};

use gpui::{
    Font, FontFeatures, FontId, FontStyle, GlyphId, Point, Role, Size, TextRun, font, point,
};
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::raster::{DRAWN_FAMILY, alphas_of, fitted_font_size};
use ndekoui_gpui::stage::{Pace, Pen, Scene, Stage};
use ndekoui_gpui::time::now_ms;

use super::parts::use_hover::use_hover;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::speech_envelope::noise_at;
use crate::components::ui::segments::{Segment, Segments};

#[derive(Clone, Copy, Debug, PartialEq)]
enum GlyphShape {
    Word {
        text: &'static str,
    },
    Icon {
        path: &'static str,
        size: f64,
        label: &'static str,
    },
}

/// From the least light to the most.
const RAMP: [&str; 9] = ["·", ":", "-", "=", "+", "*", "#", "%", "@"];

const CELL_W: f64 = 8.0;

const CELL_H: f64 = 12.0;

const GLYPH_SIZE: Pixels = px(11.0);

const WORD_WEIGHT: &str = "600";

const WORD_HEIGHT_SHARE: f64 = 0.78;

const WORD_WIDTH_SHARE: f64 = 0.9;

const ICON_SHARE: f64 = 0.86;

const COVERED_FROM: f64 = 0.3;

const SAMPLES_ACROSS: usize = 4;

const SAMPLES_DOWN: usize = 4;

/// The light comes from the top left.
const LIGHT_ACROSS: f64 = -FRAC_1_SQRT_2;

const LIGHT_DOWN: f64 = -FRAC_1_SQRT_2;

const SLOPE_GAIN: f64 = 6.0;

const FLAT_LIGHT: f64 = 0.55;

const SHIMMER: f64 = 0.08;

const SHIMMER_HERTZ: f64 = 0.22;

const SWEEP_PERIOD_S: f64 = 5.5;

const SWEEP_GAIN: f64 = 0.32;

const SWEEP_WIDTH: f64 = 0.09;

const POINTER_REACH_PX: f64 = 70.0;

const POINTER_GAIN: f64 = 0.55;

const RIPPLE_SPEED_PX_S: f64 = 260.0;

const RIPPLE_WIDTH_PX: f64 = 18.0;

const RIPPLE_GAIN: f64 = 0.6;

const RIPPLE_LIFE_MS: f64 = 1300.0;

const MORPH_MS: f64 = 760.0;

const MORPH_SWEEP_MS: f64 = 260.0;

const GHOST_FADE_MS: f64 = 320.0;

const IDLE_FRAME_MS: f64 = 50.0;

const POINTER_SETTLED_MS: f64 = 400.0;

const PHASE_SEED: f64 = 7.0;

const FAINT: f64 = 0.02;

/// A character of the art: its place in the room and its light, from 0 to 1.
#[derive(Clone, Copy, Debug, Default)]
struct Mark {
    x: f64,
    y: f64,
    light: f64,
}

impl Mark {
    fn toward(self, to: Self, share: f64) -> Self {
        Self {
            x: self.x + (to.x - self.x) * share,
            y: self.y + (to.y - self.y) * share,
            light: self.light + (to.light - self.light) * share,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Walker {
    from: Mark,
    to: Mark,
    delay: f64,
    phase: f64,
}

impl Walker {
    fn at(&self, since_morph: f64) -> Mark {
        let progress = clamp_unit((since_morph - self.delay) / MORPH_MS);
        self.from.toward(self.to, ease_in_out(progress))
    }
}

#[derive(Clone, Copy, Debug)]
struct Ripple {
    at: Point<f64>,
    started_at: f64,
}

#[derive(Clone, Copy, Debug)]
struct Pointed {
    at: Point<f64>,
    moved_at: f64,
}

#[derive(Clone, Copy, Debug)]
struct RampGlyph {
    font_id: FontId,
    id: GlyphId,
    /// From the corner of a cell to the start of the baseline.
    left: f64,
    baseline: f64,
}

#[derive(Clone, Copy, Debug, Default)]
struct Grid {
    cols: usize,
    rows: usize,
    origin_x: f64,
    origin_y: f64,
    width: f64,
    height: f64,
}

struct GlyphScene {
    shape: GlyphShape,
    /// The shape is read from a drawing, which only a paint can make.
    is_shape_unread: bool,
    has_shown_shape: bool,
    is_still: bool,
    grid: Grid,
    walkers: Vec<Walker>,
    ghosts: Vec<Mark>,
    ramp: Vec<RampGlyph>,
    ripples: Vec<Ripple>,
    pointer: Option<Pointed>,
    morph_at: f64,
    shimmer_s: f64,
}

fn clamp_unit(value: f64) -> f64 {
    value.clamp(0.0, 1.0)
}

fn smooth_step(from: f64, to: f64, value: f64) -> f64 {
    let progress = clamp_unit((value - from) / (to - from));
    progress * progress * (3.0 - 2.0 * progress)
}

fn ease_in_out(progress: f64) -> f64 {
    if progress < 0.5 {
        return 4.0 * progress.powi(3);
    }
    let from_end = 2.0 - 2.0 * progress;
    1.0 - from_end.powi(3) / 2.0
}

fn grid_of(room: Size<f64>) -> Grid {
    let cols = (room.width / CELL_W).floor().max(1.0);
    let rows = (room.height / CELL_H).floor().max(1.0);
    Grid {
        cols: cols as usize,
        rows: rows as usize,
        origin_x: (room.width - cols * CELL_W) / 2.0,
        origin_y: (room.height - rows * CELL_H) / 2.0,
        width: room.width,
        height: room.height,
    }
}

fn word_drawing_of(text: &str, width: f64, height: f64, cx: &App) -> String {
    let tallest = height * WORD_HEIGHT_SHARE;
    let widest = width * WORD_WIDTH_SHARE;
    let font_size = fitted_font_size(text, WORD_WEIGHT, tallest, widest, cx);
    let x = width / 2.0;
    let y = height / 2.0;
    format!(
        r#"<text x="{x}" y="{y}" font-family="{DRAWN_FAMILY}" font-size="{font_size}" font-weight="{WORD_WEIGHT}" text-anchor="middle" dominant-baseline="central">{text}</text>"#
    )
}

fn icon_drawing_of(path: &str, size: f64, width: f64, height: f64) -> String {
    let side = width.min(height) * ICON_SHARE;
    let scale = side / size;
    let left = (width - side) / 2.0;
    let top = (height - side) / 2.0;
    format!(r#"<path transform="translate({left} {top}) scale({scale})" d="{path}"/>"#)
}

/// How much of each cell the shape covers.
fn coverage_of(shape: GlyphShape, grid: Grid, cx: &App) -> Vec<f64> {
    let mut coverage = vec![0.0; grid.cols * grid.rows];
    let width = grid.cols as f64 * CELL_W;
    let height = grid.rows as f64 * CELL_H;
    let content = match shape {
        GlyphShape::Word { text } => word_drawing_of(text, width, height, cx),
        GlyphShape::Icon { path, size, .. } => icon_drawing_of(path, size, width, height),
    };
    let drawing = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">{content}</svg>"#
    );
    let pixels_across = width as usize;
    let pixels_down = height as usize;
    let Some(alphas) = alphas_of(&drawing, pixels_across, pixels_down, cx) else {
        return coverage;
    };
    let sample_count = SAMPLES_ACROSS * SAMPLES_DOWN;
    let whole = sample_count as f64 * f64::from(u8::MAX);
    let step_across = CELL_W / SAMPLES_ACROSS as f64;
    let step_down = CELL_H / SAMPLES_DOWN as f64;
    for (index, covered) in coverage.iter_mut().enumerate() {
        let left = (index % grid.cols) as f64 * CELL_W;
        let top = (index / grid.cols) as f64 * CELL_H;
        let mut total = 0.0;
        for sample in 0..sample_count {
            let across = (sample % SAMPLES_ACROSS) as f64 + 0.5;
            let down = (sample / SAMPLES_ACROSS) as f64 + 0.5;
            let x = (left + across * step_across) as usize;
            let y = (top + down * step_down) as usize;
            let alpha = alphas.get(y * pixels_across + x).copied();
            total += f64::from(alpha.unwrap_or(0));
        }
        *covered = total / whole;
    }
    coverage
}

fn coverage_at(coverage: &[f64], grid: Grid, col: isize, row: isize) -> f64 {
    let last_col = grid.cols as isize - 1;
    let last_row = grid.rows as isize - 1;
    let col = col.clamp(0, last_col) as usize;
    let row = row.clamp(0, last_row) as usize;
    coverage[row * grid.cols + col]
}

/// Each cell takes the mean of the nine around it.
fn softened(coverage: &[f64], grid: Grid) -> Vec<f64> {
    let mut soft = Vec::with_capacity(coverage.len());
    for index in 0..coverage.len() {
        let col = (index % grid.cols) as isize;
        let row = (index / grid.cols) as isize;
        let mut total = 0.0;
        for down in -1..=1 {
            for across in -1..=1 {
                total += coverage_at(coverage, grid, col + across, row + down);
            }
        }
        soft.push(total / 9.0);
    }
    soft
}

/// The covered cells, column by column, lit as a hill is by a low sun.
fn marks_of(coverage: &[f64], grid: Grid) -> Vec<Mark> {
    let hill = softened(coverage, grid);
    let hill = softened(&hill, grid);
    let mut marks = Vec::new();
    for col in 0..grid.cols {
        for row in 0..grid.rows {
            let covered = coverage[row * grid.cols + col];
            if covered < COVERED_FROM {
                continue;
            }
            let (across, down) = (col as isize, row as isize);
            let left = coverage_at(&hill, grid, across - 1, down);
            let right = coverage_at(&hill, grid, across + 1, down);
            let above = coverage_at(&hill, grid, across, down - 1);
            let below = coverage_at(&hill, grid, across, down + 1);
            let slope_across = (right - left) / (2.0 * CELL_W);
            let slope_down = (below - above) / (2.0 * CELL_H);
            let facing = -(slope_across * LIGHT_ACROSS + slope_down * LIGHT_DOWN);
            let lit = clamp_unit(FLAT_LIGHT + facing * SLOPE_GAIN * CELL_W);
            let edge_softening = 0.75 + 0.25 * covered;
            marks.push(Mark {
                x: grid.origin_x + col as f64 * CELL_W,
                y: grid.origin_y + row as f64 * CELL_H,
                light: lit * edge_softening,
            });
        }
    }
    marks
}

fn settled_walkers(marks: &[Mark]) -> Vec<Walker> {
    let mut walkers = Vec::with_capacity(marks.len());
    for (index, mark) in marks.iter().enumerate() {
        walkers.push(Walker {
            from: *mark,
            to: *mark,
            delay: 0.0,
            phase: noise_at(index as f64, PHASE_SEED) * TAU,
        });
    }
    walkers
}

/// Sends each character to a place of the new shape, from left to right. Those left without a place fade.
fn morphed_walkers(
    mut standing: Vec<Mark>,
    marks: &[Mark],
    width: f64,
) -> (Vec<Walker>, Vec<Mark>) {
    standing.sort_by(|first, second| {
        let across = first.x.total_cmp(&second.x);
        across.then(first.y.total_cmp(&second.y))
    });
    let old_count = standing.len();
    let count = marks.len();
    let mut is_taken = vec![false; old_count];
    let mut walkers = settled_walkers(marks);
    for (index, walker) in walkers.iter_mut().enumerate() {
        walker.delay = walker.to.x / width.max(1.0) * MORPH_SWEEP_MS;
        if old_count == 0 {
            walker.from.light = 0.0;
            continue;
        }
        let source = index * old_count / count;
        is_taken[source] = true;
        walker.from = standing[source];
    }
    let mut ghosts = Vec::new();
    for (mark, is_taken) in standing.into_iter().zip(is_taken) {
        if !is_taken {
            ghosts.push(mark);
        }
    }
    (walkers, ghosts)
}

fn sweep_at(seconds: f64, mark: Mark, grid: Grid) -> f64 {
    let cycle = (seconds % SWEEP_PERIOD_S) / SWEEP_PERIOD_S;
    let centre = cycle * 1.6 - 0.3;
    let across = mark.x / grid.width.max(1.0);
    let down = mark.y / grid.height.max(1.0);
    let diagonal = (across + down) / 2.0;
    let gap = (diagonal - centre) / SWEEP_WIDTH;
    SWEEP_GAIN * (-gap * gap).exp()
}

fn distance_to(at: Point<f64>, mark: Mark) -> f64 {
    let across = mark.x + CELL_W / 2.0 - at.x;
    let down = mark.y + CELL_H / 2.0 - at.y;
    across.hypot(down)
}

fn pointer_glow_at(pointer: Option<Pointed>, mark: Mark) -> f64 {
    let Some(pointer) = pointer else {
        return 0.0;
    };
    let reach = distance_to(pointer.at, mark) / POINTER_REACH_PX;
    let nearness = (1.0 - reach).max(0.0);
    POINTER_GAIN * nearness * nearness
}

fn ripple_at(ripple: Ripple, now: f64, mark: Mark) -> f64 {
    let age = now - ripple.started_at;
    let reach = age / 1000.0 * RIPPLE_SPEED_PX_S;
    let gap = (distance_to(ripple.at, mark) - reach) / RIPPLE_WIDTH_PX;
    let fading = 1.0 - age / RIPPLE_LIFE_MS;
    RIPPLE_GAIN * (-gap * gap).exp() * fading.max(0.0)
}

fn ramp_font() -> Font {
    Font {
        weight: FontWeight::MEDIUM,
        style: FontStyle::Normal,
        features: FontFeatures::disable_ligatures(),
        ..font(MONO)
    }
}

/// The characters of the ramp, each at the middle of its cell.
fn ramp_glyphs(window: &Window) -> Vec<RampGlyph> {
    let mut glyphs = Vec::new();
    for character in RAMP {
        let run = TextRun {
            len: character.len(),
            font: ramp_font(),
            color: black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let text = SharedString::from(character);
        let line = window
            .text_system()
            .shape_line(text, GLYPH_SIZE, &[run], None);
        let Some(shaped) = line.runs.first() else {
            continue;
        };
        let Some(glyph) = shaped.glyphs.first() else {
            continue;
        };
        let width = f64::from(line.width);
        let rise = f64::from(line.ascent - line.descent);
        glyphs.push(RampGlyph {
            font_id: shaped.font_id,
            id: glyph.id,
            left: (CELL_W - width) / 2.0,
            baseline: (CELL_H + rise) / 2.0,
        });
    }
    glyphs
}

impl GlyphScene {
    fn new(shape: GlyphShape) -> Self {
        Self {
            shape,
            is_shape_unread: true,
            has_shown_shape: false,
            is_still: false,
            grid: Grid::default(),
            walkers: Vec::new(),
            ghosts: Vec::new(),
            ramp: Vec::new(),
            ripples: Vec::new(),
            pointer: None,
            morph_at: f64::NEG_INFINITY,
            shimmer_s: 0.0,
        }
    }

    fn set_shape(&mut self, shape: GlyphShape) {
        if self.shape != shape {
            self.shape = shape;
            self.is_shape_unread = true;
        }
    }

    fn point_at(&mut self, at: Point<f64>) {
        self.pointer = Some(Pointed {
            at,
            moved_at: now_ms(),
        });
    }

    fn release(&mut self) {
        self.pointer = None;
    }

    fn ripple(&mut self, at: Point<f64>) {
        if self.is_still {
            return;
        }
        self.ripples.push(Ripple {
            at,
            started_at: now_ms(),
        });
    }

    /// A place given in shares of the room.
    fn spot_of(&self, across: f64, down: f64) -> Point<f64> {
        point(across * self.grid.width, down * self.grid.height)
    }

    fn read_shape(&mut self, now: f64, cx: &App) {
        let coverage = coverage_of(self.shape, self.grid, cx);
        let marks = marks_of(&coverage, self.grid);
        let is_at_once = self.is_still || !self.has_shown_shape;
        self.is_shape_unread = false;
        self.has_shown_shape = true;
        if is_at_once {
            self.walkers = settled_walkers(&marks);
            self.ghosts.clear();
            self.morph_at = f64::NEG_INFINITY;
            return;
        }
        let since_morph = now - self.morph_at;
        let standing = self.walkers.iter().map(|walker| walker.at(since_morph));
        let (walkers, ghosts) = morphed_walkers(standing.collect(), &marks, self.grid.width);
        self.walkers = walkers;
        self.ghosts = ghosts;
        self.morph_at = now;
    }

    fn is_busy_at(&self, now: f64) -> bool {
        let is_morphing = now - self.morph_at < MORPH_MS + MORPH_SWEEP_MS;
        let is_pointer_moving = self
            .pointer
            .is_some_and(|pointer| now - pointer.moved_at < POINTER_SETTLED_MS);
        let has_ripples = !self.ripples.is_empty();
        is_morphing || is_pointer_moving || has_ripples || self.is_shape_unread
    }

    fn light_of(&self, walker: &Walker, mark: Mark, now: f64) -> f64 {
        let light = mark.light + pointer_glow_at(self.pointer, mark);
        if self.is_still {
            return light;
        }
        let turn = self.shimmer_s * SHIMMER_HERTZ * TAU + walker.phase;
        let shimmer = SHIMMER * turn.sin();
        let sweep = sweep_at(self.shimmer_s, mark, self.grid);
        let mut rippling = 0.0;
        for ripple in &self.ripples {
            rippling += ripple_at(*ripple, now, mark);
        }
        light + shimmer + sweep + rippling
    }

    fn paint_mark(&self, pen: &mut Pen<'_>, mark: Mark, fading: f64, primary: Hsla) {
        let bounded = clamp_unit(mark.light);
        let step = bounded * self.ramp.len() as f64;
        let last = self.ramp.len() - 1;
        let glyph = self.ramp[last.min(step as usize)];
        let alpha = (0.3 + 0.7 * bounded) * fading;
        if alpha <= FAINT {
            return;
        }
        let lit_share = smooth_step(0.7, 0.95, bounded);
        let color = mix(primary, pen.ink, lit_share as f32).opacity(alpha as f32);
        let origin = pen.at(mark.x + glyph.left, mark.y + glyph.baseline);
        let _ = pen
            .window
            .paint_glyph(origin, glyph.font_id, glyph.id, GLYPH_SIZE, color);
    }
}

impl Scene for GlyphScene {
    fn fit(&mut self, room: Size<f64>, is_still: bool) {
        self.is_still = is_still;
        self.grid = grid_of(room);
        self.is_shape_unread = true;
        self.has_shown_shape = false;
        if is_still {
            self.ripples.clear();
        }
    }

    fn step(&mut self, seconds: f64, now: f64) -> Pace {
        if self.is_still {
            return Pace::Rest;
        }
        self.shimmer_s += seconds;
        self.ripples
            .retain(|ripple| now - ripple.started_at <= RIPPLE_LIFE_MS);
        if self.is_busy_at(now) {
            return Pace::Frame;
        }
        Pace::In(IDLE_FRAME_MS)
    }

    fn paint(&mut self, pen: &mut Pen<'_>) {
        let now = now_ms();
        if self.ramp.is_empty() {
            self.ramp = ramp_glyphs(pen.window);
        }
        if self.is_shape_unread {
            self.read_shape(now, pen.cx);
        }
        if self.ramp.is_empty() {
            return;
        }
        let primary = theme().primary;
        let since_morph = now - self.morph_at;
        let fading = 1.0 - since_morph / GHOST_FADE_MS;
        if fading <= 0.0 {
            self.ghosts.clear();
        }
        pen.together(|pen| {
            for ghost in &self.ghosts {
                self.paint_mark(pen, *ghost, fading, primary);
            }
            for walker in &self.walkers {
                let mut mark = walker.at(since_morph);
                mark.light = self.light_of(walker, mark, now);
                self.paint_mark(pen, mark, 1.0, primary);
            }
        });
    }
}

/// Plays the art from outside: the pointer and the demonstration do.
#[derive(Clone, Copy)]
struct GlyphArtHandle {
    scene: CopyValue<GlyphScene>,
    told: Signal<u32>,
}

impl GlyphArtHandle {
    fn point_at(self, across: f64, down: f64) {
        self.tell(|scene| {
            let at = scene.spot_of(across, down);
            scene.point_at(at);
        });
    }

    fn release(self) {
        self.tell(GlyphScene::release);
    }

    fn ripple(self, across: f64, down: f64) {
        self.tell(|scene| {
            let at = scene.spot_of(across, down);
            scene.ripple(at);
        });
    }

    fn tell(self, change: impl FnOnce(&mut GlyphScene)) {
        self.scene.with_mut(change);
        self.told.with_mut(|told| *told = told.wrapping_add(1));
    }
}

#[track_caller]
fn use_glyph_art(window: &mut Window, cx: &mut App, shape: GlyphShape) -> GlyphArtHandle {
    let scene = use_hook(window, cx, || CopyValue::new(GlyphScene::new(shape)));
    let told = use_signal(window, cx, || 0);
    GlyphArtHandle { scene, told }
}

fn label_of(shape: GlyphShape) -> &'static str {
    match shape {
        GlyphShape::Word { text } => text,
        GlyphShape::Icon { label, .. } => label,
    }
}

fn place_in(event: &PointerEvent) -> Point<f64> {
    let spot = event.element_coordinates();
    point(spot.x, spot.y)
}

struct GlyphArt {
    key: Key,
    shape: GlyphShape,
    handle: GlyphArtHandle,
}

component!(GlyphArt);

impl GlyphArt {
    #[track_caller]
    fn new(shape: GlyphShape, handle: GlyphArtHandle) -> Self {
        Self {
            key: Key::here(),
            shape,
            handle,
        }
    }
}

impl RenderOnce for GlyphArt {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { shape, handle, .. } = self;

        handle.scene.with_mut(|scene| scene.set_shape(shape));
        let ink = Look::new().text_color(theme().foreground);
        html::tag()
            .look(Look::new().relative().w_full().aspect_ratio(2.0))
            .role(Role::Image)
            .aria_label(label_of(shape))
            .on_pointer_move(move |event: PointerEvent| {
                let at = place_in(&event);
                handle.tell(|scene| scene.point_at(at));
            })
            .on_pointer_leave(move |_| handle.release())
            .on_pointer_down(move |event: PointerEvent| {
                let at = place_in(&event);
                handle.tell(|scene| scene.ripple(at));
            })
            .child(Stage::new(handle.scene).look(ink))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum ShapeChoice {
    Word,
    Bolt,
    Drop,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum GlyphBeat {
    Shape(ShapeChoice),
    Ripple { across: f64, down: f64 },
    Point { across: f64, down: f64 },
    Release,
}

const WORD_SHAPE: GlyphShape = GlyphShape::Word { text: "Light" };

const BOLT_SHAPE: GlyphShape = GlyphShape::Icon {
    path: "M13.2 1.8 4.6 13.4h6.1l-1.9 8.8 9.6-12.6h-6.3l1.1-7.8Z",
    size: 24.0,
    label: "A lightning bolt drawn in characters",
};

const DROP_SHAPE: GlyphShape = GlyphShape::Icon {
    path: "M12 2.5c4 4.8 6.5 8 6.5 11.5a6.5 6.5 0 0 1-13 0C5.5 10.5 8 7.3 12 2.5Z",
    size: 24.0,
    label: "A water drop drawn in characters",
};

fn shape_of(choice: ShapeChoice) -> GlyphShape {
    match choice {
        ShapeChoice::Word => WORD_SHAPE,
        ShapeChoice::Bolt => BOLT_SHAPE,
        ShapeChoice::Drop => DROP_SHAPE,
    }
}

fn value_of(choice: ShapeChoice) -> String {
    match choice {
        ShapeChoice::Word => "word".to_string(),
        ShapeChoice::Bolt => "bolt".to_string(),
        ShapeChoice::Drop => "drop".to_string(),
    }
}

fn choice_of(value: &str) -> ShapeChoice {
    match value {
        "bolt" => ShapeChoice::Bolt,
        "drop" => ShapeChoice::Drop,
        _ => ShapeChoice::Word,
    }
}

fn choices() -> Vec<Segment> {
    vec![
        Segment::new("word", "Word"),
        Segment::new("bolt", "Bolt"),
        Segment::new("drop", "Drop"),
    ]
}

const PASS: [f64; 6] = [0.18, 0.3, 0.42, 0.54, 0.66, 0.78];

const PASS_STEP_MS: f64 = 110.0;

const LOOP_AFTER_MS: f64 = 2200.0;

fn glyph_beats() -> Vec<(f64, GlyphBeat)> {
    let mut beats = vec![
        (
            1600.0,
            GlyphBeat::Ripple {
                across: 0.32,
                down: 0.45,
            },
        ),
        (2400.0, GlyphBeat::Shape(ShapeChoice::Bolt)),
        (
            2200.0,
            GlyphBeat::Point {
                across: 0.06,
                down: 0.5,
            },
        ),
    ];
    for across in PASS {
        beats.push((PASS_STEP_MS, GlyphBeat::Point { across, down: 0.5 }));
    }
    beats.push((300.0, GlyphBeat::Release));
    beats.push((1600.0, GlyphBeat::Shape(ShapeChoice::Drop)));
    beats.push((
        2000.0,
        GlyphBeat::Ripple {
            across: 0.5,
            down: 0.62,
        },
    ));
    beats.push((2400.0, GlyphBeat::Shape(ShapeChoice::Word)));
    beats
}

fn play_beat(beat: GlyphBeat, choice: Signal<ShapeChoice>, art: GlyphArtHandle) {
    match beat {
        GlyphBeat::Shape(shape) => choice.set(shape),
        GlyphBeat::Ripple { across, down } => art.ripple(across, down),
        GlyphBeat::Point { across, down } => art.point_at(across, down),
        GlyphBeat::Release => art.release(),
    }
}

pub struct TextEffect04 {
    key: Key,
}

component!(TextEffect04);
ndekoui_gpui::default_new!(TextEffect04);

impl TextEffect04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextEffect04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let choice = use_signal(window, cx, || ShapeChoice::Word);
        let art = use_glyph_art(window, cx, WORD_SHAPE);
        let hover = use_hover(window, cx);
        let was_stopped = use_hook(window, cx, || CopyValue::new(false));
        let is_hovered = hover.is_hovered();
        let mut steps = Vec::new();
        for (after, beat) in glyph_beats() {
            let step = AutoplayStep::new(after, move || play_beat(beat, choice, art));
            steps.push(step);
        }
        let autoplay = use_autoplay(
            window,
            cx,
            steps,
            AutoplayOptions::new()
                .loop_after(LOOP_AFTER_MS)
                .on_reset(move || choice.set(ShapeChoice::Word))
                .enabled(!is_hovered),
        );
        let is_demo_stopped = !autoplay.is_autoplaying() && !is_hovered;
        let has_changed = was_stopped.get() != is_demo_stopped;
        if has_changed {
            was_stopped.set(is_demo_stopped);
            if is_demo_stopped {
                art.scene.with_mut(GlyphScene::release);
            }
        }
        let current = choice.get();
        div()
            .look(
                Look::new()
                    .relative()
                    .flex()
                    .w_full()
                    .max_w(rems(36.0))
                    .flex_col()
                    .items_center()
                    .gap_4(),
            )
            .child(
                html::tag()
                    .look(Look::new().w_full())
                    .on_pointer_enter(move |event| hover.starts(event))
                    .on_pointer_leave(move |_| hover.ends())
                    .child(GlyphArt::new(shape_of(current), art)),
            )
            .child(
                Segments::new()
                    .value(value_of(current))
                    .segments(choices())
                    .on_value_change(move |value: String| choice.set(choice_of(&value)))
                    .label("Shape"),
            )
            .child(autoplay.probe())
    }
}

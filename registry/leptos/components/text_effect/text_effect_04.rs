use std::cell::RefCell;
use std::cmp::Ordering;
use std::f64::consts::{FRAC_1_SQRT_2, TAU};
use std::rc::Rc;
use std::time::Duration;

use leptos::html::{Canvas, Div, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys;
use leptos::web_sys::js_sys::{Array, Function, Object, Reflect, Uint8ClampedArray};
use leptos::web_sys::{
    HtmlCanvasElement, HtmlElement, MutationObserver, MutationObserverInit, PointerEvent,
    ResizeObserver,
};

use super::parts::use_hover::use_hover;
use super::parts::use_play_while_seen::use_play_while_seen;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::speech_envelope::noise_at;
use crate::components::ui::segments::{Segment, Segments};

/// A word, or an icon drawn from one SVG path in a square of `size` units,
/// as an icon of 24 by 24 is. `label` says what the icon shows, read by
/// screen readers.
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

/// Where the grid of characters sits in the art, in CSS pixels.
#[derive(Clone, Copy, Debug, Default)]
struct Layout {
    width: f64,
    height: f64,
    cols: usize,
    rows: usize,
    origin_x: f64,
    origin_y: f64,
}

/// The covered cells of a shape, from left to right, and how lit each one
/// is.
struct Field {
    cells: Vec<usize>,
    brightness: Vec<f64>,
}

/// How much of each cell the shape covers, and the size the word was drawn
/// at.
struct Coverage {
    cells: Vec<f64>,
    word_size: f64,
}

/// One character: it travels from where it was to its cell when the shape
/// changes.
#[derive(Clone, Copy, Debug, Default)]
struct Traveller {
    from_x: f64,
    from_y: f64,
    from_light: f64,
    to_x: f64,
    to_y: f64,
    to_light: f64,
    delay: f64,
    phase: f64,
}

/// Where a character stands, and how lit it is. A character a smaller
/// shape has no cell for fades where it stood.
#[derive(Clone, Copy, Debug, Default)]
struct Spot {
    x: f64,
    y: f64,
    light: f64,
}

/// The characters of a swarm where they stand now, with their order from
/// left to right.
struct Standing {
    spots: Vec<Spot>,
    order: Vec<usize>,
}

struct Morph {
    swarm: Vec<Traveller>,
    ghosts: Vec<Spot>,
}

struct Ripple {
    x: f64,
    y: f64,
    started_at: f64,
}

#[derive(Clone, Copy)]
struct Pointer {
    x: f64,
    y: f64,
    moved_at: f64,
}

struct Atlas {
    canvas: HtmlCanvasElement,
    glyph_count: usize,
    ratio: f64,
}

struct Inks {
    ink: String,
    lit: String,
}

const DEFAULT_RAMP: &str = "·:-=+*#%@";

const CELL_W: f64 = 8.0;

const CELL_H: f64 = 12.0;

const GLYPH_FONT_PX: f64 = 11.0;

const GLYPH_FONT: &str = "ui-monospace, SFMono-Regular, Menlo, Consolas, monospace";

/// A backing store above two device pixels a point costs four times the
/// fill for a picture nobody sees sharper.
const MAX_PIXEL_RATIO: f64 = 2.0;

/// A word fills this share of the height of the art, less when it is long;
/// an icon this share of its shorter side.
const WORD_HEIGHT_SHARE: f64 = 0.78;

const WORD_WIDTH_SHARE: f64 = 0.9;

const ICON_SHARE: f64 = 0.86;

/// A cell this much covered by the shape holds a character.
const COVERED_FROM: f64 = 0.3;

/// The light comes from the top left: a slope that faces it is lit, a slope
/// that turns away is in shade.
const LIGHT_ACROSS: f64 = -FRAC_1_SQRT_2;

const LIGHT_DOWN: f64 = -FRAC_1_SQRT_2;

const SLOPE_GAIN: f64 = 6.0;

const FLAT_LIGHT: f64 = 0.55;

const SHIMMER: f64 = 0.08;

const SHIMMER_HERTZ: f64 = 0.22;

/// A band of light crosses the art from the top left every few seconds.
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

/// Characters set off from left to right, the last this long after the
/// first.
const MORPH_SWEEP_MS: f64 = 260.0;

const GHOST_FADE_MS: f64 = 320.0;

/// While something moves the art draws thirty frames a second, and twenty
/// while it only shimmers.
const BUSY_FRAME_MS: f64 = 33.0;

const IDLE_FRAME_MS: f64 = 50.0;

/// A pointer that stopped this long ago only shimmers.
const POINTER_SETTLED_MS: f64 = 400.0;

/// A frame that comes late moves the shimmer no further than this long
/// would.
const LONGEST_STEP_MS: f64 = 100.0;

const SAMPLES_ACROSS: usize = 4;

const SAMPLES_DOWN: usize = 4;

const PHASE_SEED: f64 = 7.0;

const TOUCH: &str = "touch";

const ART_CLASS: &str = "relative aspect-[2/1] w-full";

const OVERLAY_CLASS: &str = "selection:bg-primary/20 absolute inset-0 flex items-center justify-center leading-none font-semibold whitespace-nowrap text-transparent selection:text-transparent forced-colors:text-[color:CanvasText]";

const WORD_CANVAS_CLASS: &str = "text-foreground absolute inset-0 size-full forced-colors:hidden";

const ICON_CANVAS_CLASS: &str = "text-foreground absolute inset-0 size-full";

fn now_of() -> f64 {
    let performance = window().performance();
    performance.map(|clock| clock.now()).unwrap_or_default()
}

fn known_ratio_of(ratio: f64) -> f64 {
    if ratio > 0.0 {
        return ratio;
    }
    1.0
}

fn pixel_ratio_of() -> f64 {
    let screen_ratio = window().device_pixel_ratio();
    let known_ratio = known_ratio_of(screen_ratio);
    known_ratio.min(MAX_PIXEL_RATIO)
}

fn clamp_unit(value: f64) -> f64 {
    let at_least = value.max(0.0);
    at_least.min(1.0)
}

fn smooth_step(from: f64, to: f64, value: f64) -> f64 {
    let progress = clamp_unit((value - from) / (to - from));
    progress * progress * (3.0 - 2.0 * progress)
}

fn ease_in_out(progress: f64) -> f64 {
    if progress < 0.5 {
        return 4.0 * progress * progress * progress;
    }
    let from_end = -2.0 * progress + 2.0;
    1.0 - (from_end * from_end * from_end) / 2.0
}

fn shape_key_of(shape: GlyphShape) -> String {
    match shape {
        GlyphShape::Word { text } => format!("word:{text}"),
        GlyphShape::Icon { path, size, .. } => format!("icon:{size}:{path}"),
    }
}

fn layout_of(width: f64, height: f64) -> Layout {
    let across = (width / CELL_W).floor();
    let down = (height / CELL_H).floor();
    let cols = across.max(1.0);
    let rows = down.max(1.0);
    let origin_x = (width - cols * CELL_W) / 2.0;
    let origin_y = (height - rows * CELL_H) / 2.0;
    Layout {
        width,
        height,
        cols: cols as usize,
        rows: rows as usize,
        origin_x,
        origin_y,
    }
}

/// The 2D context of a canvas, drawn on through its methods by name, as
/// the crates bind no canvas drawing.
struct Pen {
    context: JsValue,
}

fn numbers_of(values: &[f64]) -> Array {
    let arguments = Array::new();
    for value in values {
        let number = JsValue::from_f64(*value);
        arguments.push(&number);
    }
    arguments
}

impl Pen {
    fn call_with(&self, method: &str, arguments: &Array) -> Option<JsValue> {
        let key = JsValue::from_str(method);
        let found = Reflect::get(&self.context, &key).ok()?;
        let function = found.dyn_into::<Function>().ok()?;
        Reflect::apply(&function, &self.context, arguments).ok()
    }

    fn call(&self, method: &str, values: &[f64]) {
        let arguments = numbers_of(values);
        let _ = self.call_with(method, &arguments);
    }

    fn set_number(&self, property: &str, value: f64) {
        let key = JsValue::from_str(property);
        let number = JsValue::from_f64(value);
        let _ = Reflect::set(&self.context, &key, &number);
    }

    fn set_text(&self, property: &str, value: &str) {
        let key = JsValue::from_str(property);
        let text = JsValue::from_str(value);
        let _ = Reflect::set(&self.context, &key, &text);
    }

    fn fill_text(&self, text: &str, x: f64, y: f64) {
        let shown = JsValue::from_str(text);
        let across = JsValue::from_f64(x);
        let down = JsValue::from_f64(y);
        let arguments = Array::of3(&shown, &across, &down);
        let _ = self.call_with("fillText", &arguments);
    }

    fn measured_width_of(&self, text: &str) -> f64 {
        let shown = JsValue::from_str(text);
        let arguments = Array::of1(&shown);
        let Some(metrics) = self.call_with("measureText", &arguments) else {
            return 0.0;
        };
        let key = JsValue::from_str("width");
        let width = Reflect::get(&metrics, &key).unwrap_or_default();
        width.as_f64().unwrap_or_default()
    }
}

fn pen_of(canvas: &HtmlCanvasElement) -> Option<Pen> {
    let asked = canvas.get_context("2d");
    let found = asked.ok().flatten()?;
    let context = JsValue::from(found);
    Some(Pen { context })
}

/// A pen whose pixels are read back, which the browser keeps in memory
/// for that.
fn reading_pen_of(canvas: &HtmlCanvasElement) -> Option<Pen> {
    let options = Object::new();
    let key = JsValue::from_str("willReadFrequently");
    let _ = Reflect::set(&options, &key, &JsValue::TRUE);
    let asked = canvas.get_context_with_context_options("2d", &options);
    let found = asked.ok().flatten()?;
    let context = JsValue::from(found);
    Some(Pen { context })
}

fn canvas_made() -> Option<HtmlCanvasElement> {
    let made = document().create_element("canvas").ok()?;
    made.dyn_into::<HtmlCanvasElement>().ok()
}

/// A `Path2D` of the SVG path `data`.
fn outline_of(data: &str) -> Option<JsValue> {
    let global = js_sys::global();
    let key = JsValue::from_str("Path2D");
    let found = Reflect::get(&global, &key).ok()?;
    let constructor = found.dyn_into::<Function>().ok()?;
    let source = JsValue::from_str(data);
    let arguments = Array::of1(&source);
    Reflect::construct(&constructor, &arguments).ok()
}

fn word_size_of(tallest: f64, room: f64, measured: f64) -> f64 {
    if measured > room {
        return (tallest * room) / measured;
    }
    tallest
}

/// Draws the word as large as the art allows and hands back its size, so
/// the readable copy over the art can match it.
fn draw_word(pen: &Pen, text: &str, width: f64, height: f64, family: &str) -> f64 {
    let tallest = height * WORD_HEIGHT_SHARE;
    let tallest_font = format!("600 {tallest}px {family}");
    pen.set_text("font", &tallest_font);
    let measured = pen.measured_width_of(text);
    let room = width * WORD_WIDTH_SHARE;
    let size = word_size_of(tallest, room, measured);
    let font = format!("600 {size}px {family}");
    pen.set_text("font", &font);
    pen.set_text("textAlign", "center");
    pen.set_text("textBaseline", "middle");
    pen.fill_text(text, width / 2.0, height / 2.0);
    size
}

fn draw_icon(pen: &Pen, path: &str, size: f64, width: f64, height: f64) {
    let side = width.min(height) * ICON_SHARE;
    let scale = side / size;
    let left = (width - side) / 2.0;
    let top = (height - side) / 2.0;
    pen.call("setTransform", &[scale, 0.0, 0.0, scale, left, top]);
    let Some(outline) = outline_of(path) else {
        return;
    };
    let arguments = Array::of1(&outline);
    let _ = pen.call_with("fill", &arguments);
}

/// Draws the shape and hands back the size of a word, or 0 for an icon.
fn draw_shape(pen: &Pen, shape: GlyphShape, width: f64, height: f64, family: &str) -> f64 {
    match shape {
        GlyphShape::Word { text } => draw_word(pen, text, width, height, family),
        GlyphShape::Icon { path, size, .. } => {
            draw_icon(pen, path, size, width, height);
            0.0
        }
    }
}

fn pixels_of(pen: &Pen, width: f64, height: f64) -> Option<Vec<u8>> {
    let area = numbers_of(&[0.0, 0.0, width, height]);
    let image = pen.call_with("getImageData", &area)?;
    let key = JsValue::from_str("data");
    let data = Reflect::get(&image, &key).ok()?;
    let bytes = data.dyn_into::<Uint8ClampedArray>().ok()?;
    Some(bytes.to_vec())
}

/// The pixel `sample` of `samples` across a cell takes, in a row or a
/// column of cells of side `cell`.
fn sample_of(index: usize, sample: usize, cell: f64, samples: usize) -> usize {
    let offset = ((sample as f64 + 0.5) * cell) / samples as f64;
    let place = index as f64 * cell + offset;
    place.floor() as usize
}

/// How much of each cell the shape covers, from 0 to 1, read from a
/// drawing of it at the size of the grid.
fn coverage_of(shape: GlyphShape, layout: &Layout, family: &str) -> Coverage {
    let width = layout.cols as f64 * CELL_W;
    let height = layout.rows as f64 * CELL_H;
    let mut cells = vec![0.0; layout.cols * layout.rows];
    let sketch = canvas_made();
    let Some(sketch) = sketch else {
        return Coverage {
            cells,
            word_size: 0.0,
        };
    };
    sketch.set_width(width as u32);
    sketch.set_height(height as u32);
    let Some(pen) = reading_pen_of(&sketch) else {
        return Coverage {
            cells,
            word_size: 0.0,
        };
    };
    pen.set_text("fillStyle", "black");
    let word_size = draw_shape(&pen, shape, width, height, family);
    let Some(pixels) = pixels_of(&pen, width, height) else {
        return Coverage { cells, word_size };
    };
    let row_width = width as usize;
    let sample_count = (SAMPLES_ACROSS * SAMPLES_DOWN) as f64;
    for row in 0..layout.rows {
        for col in 0..layout.cols {
            let mut total = 0.0;
            for down in 0..SAMPLES_DOWN {
                let y = sample_of(row, down, CELL_H, SAMPLES_DOWN);
                for across in 0..SAMPLES_ACROSS {
                    let x = sample_of(col, across, CELL_W, SAMPLES_ACROSS);
                    let alpha_index = (y * row_width + x) * 4 + 3;
                    total += f64::from(pixels[alpha_index]);
                }
            }
            cells[row * layout.cols + col] = total / (sample_count * 255.0);
        }
    }
    Coverage { cells, word_size }
}

fn coverage_at(coverage: &[f64], layout: &Layout, col: i64, row: i64) -> f64 {
    let last_col = layout.cols as i64 - 1;
    let last_row = layout.rows as i64 - 1;
    let col_at_least = col.max(0);
    let row_at_least = row.max(0);
    let bounded_col = col_at_least.min(last_col);
    let bounded_row = row_at_least.min(last_row);
    let index = bounded_row * layout.cols as i64 + bounded_col;
    coverage[index as usize]
}

/// The shape as a gentle hill: each cell is the mean of its neighbours, so
/// the slopes run over two or three cells.
fn softened(coverage: &[f64], layout: &Layout) -> Vec<f64> {
    let mut soft = vec![0.0; coverage.len()];
    for row in 0..layout.rows {
        for col in 0..layout.cols {
            let mut total = 0.0;
            for down in -1..=1 {
                for across in -1..=1 {
                    let at_col = col as i64 + across;
                    let at_row = row as i64 + down;
                    total += coverage_at(coverage, layout, at_col, at_row);
                }
            }
            soft[row * layout.cols + col] = total / 9.0;
        }
    }
    soft
}

/// The covered cells, from left to right, each lit by how much its slope
/// faces the light.
fn field_of(coverage: &[f64], layout: &Layout) -> Field {
    let first_pass = softened(coverage, layout);
    let hill = softened(&first_pass, layout);
    let mut cells = Vec::new();
    let mut brightness = Vec::new();
    for col in 0..layout.cols {
        for row in 0..layout.rows {
            let index = row * layout.cols + col;
            let covered = coverage[index];
            if covered < COVERED_FROM {
                continue;
            }
            let at_col = col as i64;
            let at_row = row as i64;
            let left = coverage_at(&hill, layout, at_col - 1, at_row);
            let right = coverage_at(&hill, layout, at_col + 1, at_row);
            let above = coverage_at(&hill, layout, at_col, at_row - 1);
            let below = coverage_at(&hill, layout, at_col, at_row + 1);
            let slope_across = (right - left) / (2.0 * CELL_W);
            let slope_down = (below - above) / (2.0 * CELL_H);
            let facing = -(slope_across * LIGHT_ACROSS + slope_down * LIGHT_DOWN);
            let lit = clamp_unit(FLAT_LIGHT + facing * SLOPE_GAIN * CELL_W);
            let edge_softening = 0.75 + 0.25 * covered;
            cells.push(index);
            brightness.push(lit * edge_softening);
        }
    }
    Field { cells, brightness }
}

fn cell_left_of(layout: &Layout, cell: usize) -> f64 {
    let col = cell % layout.cols;
    layout.origin_x + col as f64 * CELL_W
}

fn cell_top_of(layout: &Layout, cell: usize) -> f64 {
    let row = cell / layout.cols;
    layout.origin_y + row as f64 * CELL_H
}

fn phase_of(index: usize) -> f64 {
    let noise = noise_at(index as f64, PHASE_SEED);
    noise * TAU
}

/// How far a character has gone on its way to its cell, from 0 to 1.
fn travel_of(traveller: &Traveller, since_morph: f64) -> f64 {
    let started = since_morph - traveller.delay;
    let progress = clamp_unit(started / MORPH_MS);
    ease_in_out(progress)
}

/// Where a character stands after `since_morph` of its travel.
fn spot_of(traveller: &Traveller, since_morph: f64) -> Spot {
    let travel = travel_of(traveller, since_morph);
    let x = traveller.from_x + (traveller.to_x - traveller.from_x) * travel;
    let y = traveller.from_y + (traveller.to_y - traveller.from_y) * travel;
    let light = traveller.from_light + (traveller.to_light - traveller.from_light) * travel;
    Spot { x, y, light }
}

/// Every character standing in its cell at once, with no travel.
fn settled_swarm_of(field: &Field, layout: &Layout) -> Vec<Traveller> {
    let mut swarm = Vec::with_capacity(field.cells.len());
    for (index, cell) in field.cells.iter().enumerate() {
        let x = cell_left_of(layout, *cell);
        let y = cell_top_of(layout, *cell);
        let light = field.brightness[index];
        swarm.push(Traveller {
            from_x: x,
            from_y: y,
            from_light: light,
            to_x: x,
            to_y: y,
            to_light: light,
            delay: 0.0,
            phase: phase_of(index),
        });
    }
    swarm
}

fn left_to_right(first: &Spot, second: &Spot) -> Ordering {
    let across = first.x.partial_cmp(&second.x);
    let across = across.unwrap_or(Ordering::Equal);
    let down = first.y.partial_cmp(&second.y);
    let down = down.unwrap_or(Ordering::Equal);
    across.then(down)
}

/// Where each character of a swarm stands now, and how lit it is, sorted
/// from left to right.
fn standing_of(swarm: &[Traveller], since_morph: f64) -> Standing {
    let mut spots = Vec::with_capacity(swarm.len());
    for traveller in swarm {
        spots.push(spot_of(traveller, since_morph));
    }
    let mut order: Vec<usize> = (0..spots.len()).collect();
    order.sort_by(|first, second| left_to_right(&spots[*first], &spots[*second]));
    Standing { spots, order }
}

/// The characters of the old shape set off for the cells of the new one,
/// the leftmost to the leftmost, so the shape re-forms across rather than
/// in a scramble. When the new shape has more cells, some characters split
/// in two; when it has fewer, the ones left over fade where they stand.
fn morphed_swarm_of(
    current: &[Traveller],
    since_morph: f64,
    field: &Field,
    layout: &Layout,
) -> Morph {
    let count = field.cells.len();
    let standing = standing_of(current, since_morph);
    let old_count = current.len();
    let mut is_taken = vec![false; old_count];
    let mut swarm = Vec::with_capacity(count);
    let sweep_width = layout.width.max(1.0);
    for (index, cell) in field.cells.iter().enumerate() {
        let to_x = cell_left_of(layout, *cell);
        let to_y = cell_top_of(layout, *cell);
        let mut traveller = Traveller {
            from_x: to_x,
            from_y: to_y,
            from_light: 0.0,
            to_x,
            to_y,
            to_light: field.brightness[index],
            delay: (to_x / sweep_width) * MORPH_SWEEP_MS,
            phase: phase_of(index),
        };
        if old_count > 0 {
            let share = (index * old_count) / count;
            let source = standing.order[share];
            is_taken[source] = true;
            let from = standing.spots[source];
            traveller.from_x = from.x;
            traveller.from_y = from.y;
            traveller.from_light = from.light;
        }
        swarm.push(traveller);
    }
    let mut ghosts = Vec::new();
    for (spot, is_kept) in standing.spots.iter().zip(&is_taken) {
        if *is_kept {
            continue;
        }
        ghosts.push(*spot);
    }
    Morph { swarm, ghosts }
}

fn atlas_of(glyphs: &[String], ink: &str, lit: &str) -> Option<Atlas> {
    let ratio = pixel_ratio_of();
    let cell_width = CELL_W * ratio;
    let cell_height = CELL_H * ratio;
    let canvas = canvas_made()?;
    let glyph_count = glyphs.len();
    let strip_width = (glyph_count as f64 * cell_width).ceil();
    let strip_height = (2.0 * cell_height).ceil();
    canvas.set_width(strip_width as u32);
    canvas.set_height(strip_height as u32);
    let pen = pen_of(&canvas)?;
    let font_px = GLYPH_FONT_PX * ratio;
    let font = format!("500 {font_px}px {GLYPH_FONT}");
    pen.set_text("font", &font);
    pen.set_text("textAlign", "center");
    pen.set_text("textBaseline", "middle");
    for (index, glyph) in glyphs.iter().enumerate() {
        let x = index as f64 * cell_width + cell_width / 2.0;
        pen.set_text("fillStyle", ink);
        pen.fill_text(glyph, x, cell_height / 2.0);
        pen.set_text("fillStyle", lit);
        pen.fill_text(glyph, x, cell_height + cell_height / 2.0);
    }
    Some(Atlas {
        canvas,
        glyph_count,
        ratio,
    })
}

fn lit_or(lit: &str, ink: &str) -> String {
    if lit.is_empty() {
        return ink.to_string();
    }
    lit.to_string()
}

fn inks_of(canvas: &HtmlCanvasElement) -> Inks {
    let computed = window().get_computed_style(canvas);
    let Some(styles) = computed.ok().flatten() else {
        return Inks {
            ink: String::new(),
            lit: String::new(),
        };
    };
    let ink = styles.get_property_value("color").unwrap_or_default();
    let primary = styles.get_property_value("--primary").unwrap_or_default();
    let lit = lit_or(primary.trim(), &ink);
    Inks { ink, lit }
}

fn font_family_of(element: &HtmlElement) -> String {
    let computed = window().get_computed_style(element);
    let Some(styles) = computed.ok().flatten() else {
        return String::new();
    };
    styles.get_property_value("font-family").unwrap_or_default()
}

/// A canvas holds the colours it was drawn with: it is told when the theme
/// of the page changes.
fn theme_watch_of(on_change: &Closure<dyn Fn()>) -> Option<MutationObserver> {
    let function = on_change.as_ref().unchecked_ref();
    let observer = MutationObserver::new(function).ok()?;
    let options = MutationObserverInit::new();
    options.set_attributes(true);
    let class = JsValue::from_str("class");
    let style = JsValue::from_str("style");
    let theme = JsValue::from_str("data-theme");
    let filter = Array::of3(&class, &style, &theme);
    options.set_attribute_filter(&filter);
    let root = document().document_element()?;
    observer.observe_with_options(&root, &options).ok()?;
    Some(observer)
}

fn sweep_at(seconds: f64, x: f64, y: f64, layout: &Layout) -> f64 {
    let cycle = (seconds % SWEEP_PERIOD_S) / SWEEP_PERIOD_S;
    let centre = cycle * 1.6 - 0.3;
    let across = x / layout.width.max(1.0);
    let down = y / layout.height.max(1.0);
    let diagonal = (across + down) / 2.0;
    let gap = (diagonal - centre) / SWEEP_WIDTH;
    SWEEP_GAIN * (-gap * gap).exp()
}

fn pointer_glow_at(pointer: Option<Pointer>, x: f64, y: f64) -> f64 {
    let Some(pointer) = pointer else {
        return 0.0;
    };
    let distance = (x - pointer.x).hypot(y - pointer.y);
    let left_of_reach = 1.0 - distance / POINTER_REACH_PX;
    let nearness = left_of_reach.max(0.0);
    POINTER_GAIN * nearness * nearness
}

fn ripple_at(ripples: &[Ripple], now: f64, x: f64, y: f64) -> f64 {
    let mut total = 0.0;
    for ripple in ripples {
        let age = now - ripple.started_at;
        let reach = (age / 1000.0) * RIPPLE_SPEED_PX_S;
        let distance = (x - ripple.x).hypot(y - ripple.y);
        let gap = (distance - reach) / RIPPLE_WIDTH_PX;
        let fading = 1.0 - age / RIPPLE_LIFE_MS;
        total += RIPPLE_GAIN * (-gap * gap).exp() * fading.max(0.0);
    }
    total
}

/// Copies one character of the atlas, from its row at `source_y`, onto the
/// cell at `x`, `y`.
fn stamp(pen: &Pen, atlas: &Atlas, alpha: f64, source_x: f64, source_y: f64, x: f64, y: f64) {
    let source_width = CELL_W * atlas.ratio;
    let source_height = CELL_H * atlas.ratio;
    pen.set_number("globalAlpha", alpha);
    let arguments = numbers_of(&[
        source_x,
        source_y,
        source_width,
        source_height,
        x,
        y,
        CELL_W,
        CELL_H,
    ]);
    arguments.unshift(&atlas.canvas);
    let _ = pen.call_with("drawImage", &arguments);
}

fn draw_glyph(pen: &Pen, atlas: &Atlas, light: f64, alpha_scale: f64, x: f64, y: f64) {
    let bounded = clamp_unit(light);
    let count = atlas.glyph_count as f64;
    let picked = (bounded * count).floor();
    let glyph = picked.min(count - 1.0);
    let alpha = (0.3 + 0.7 * bounded) * alpha_scale;
    let lit_share = smooth_step(0.7, 0.95, bounded);
    let ink_alpha = alpha * (1.0 - lit_share);
    let lit_alpha = alpha * lit_share;
    let source_width = CELL_W * atlas.ratio;
    let source_height = CELL_H * atlas.ratio;
    let source_x = glyph * source_width;
    if ink_alpha > 0.02 {
        stamp(pen, atlas, ink_alpha, source_x, 0.0, x, y);
    }
    if lit_alpha > 0.02 {
        stamp(pen, atlas, lit_alpha, source_x, source_height, x, y);
    }
}

fn frame_wait_of(is_busy: bool) -> f64 {
    if is_busy {
        return BUSY_FRAME_MS;
    }
    IDLE_FRAME_MS
}

fn overlay_font_of(shape: GlyphShape, size: f64) -> String {
    let GlyphShape::Word { .. } = shape else {
        return String::new();
    };
    let rounded = (size * 100.0).round() / 100.0;
    format!("{rounded}px")
}

/// The art on its canvas. It owns every frame: the component hands it a
/// shape and whether it may play, and it asks for frames only while it
/// plays, thirty a second while something moves and twenty while it only
/// shimmers, none off screen. Under reduced motion it draws a still frame
/// on each change.
struct Engine {
    canvas: HtmlCanvasElement,
    host: HtmlElement,
    overlay: HtmlElement,
    pen: Option<Pen>,
    is_still: bool,
    glyphs: Vec<String>,
    ripples: Vec<Ripple>,
    shape: GlyphShape,
    shape_key: String,
    is_playing: bool,
    layout: Layout,
    backing_ratio: f64,
    swarm: Vec<Traveller>,
    ghosts: Vec<Spot>,
    atlas: Option<Atlas>,
    pointer: Option<Pointer>,
    morph_at: f64,
    ghosts_at: f64,
    shimmer_seconds: f64,
    last_frame_at: f64,
    frame: Option<AnimationFrameRequestHandle>,
    timer: Option<TimeoutHandle>,
}

type SharedEngine = Rc<RefCell<Engine>>;

fn host_layout_of(host: &HtmlElement) -> Layout {
    let width = f64::from(host.client_width());
    let height = f64::from(host.client_height());
    layout_of(width, height)
}

fn rebuild_atlas(engine: &mut Engine) {
    let inks = inks_of(&engine.canvas);
    engine.atlas = atlas_of(&engine.glyphs, &inks.ink, &inks.lit);
}

/// A zoom changes the ratio without resizing the box: frames keep the
/// ratio the canvas was sized with until the next resize.
fn size_canvas(engine: &mut Engine) {
    engine.backing_ratio = pixel_ratio_of();
    let width = (engine.layout.width * engine.backing_ratio).round() as u32;
    let height = (engine.layout.height * engine.backing_ratio).round() as u32;
    if engine.canvas.width() != width {
        engine.canvas.set_width(width);
    }
    if engine.canvas.height() != height {
        engine.canvas.set_height(height);
    }
}

fn field_for_shape(engine: &Engine) -> Field {
    let family = font_family_of(&engine.host);
    let drawn = coverage_of(engine.shape, &engine.layout, &family);
    let font_size = overlay_font_of(engine.shape, drawn.word_size);
    let style = engine.overlay.style();
    let _ = style.set_property("font-size", &font_size);
    field_of(&drawn.cells, &engine.layout)
}

fn settle(engine: &mut Engine) {
    let field = field_for_shape(engine);
    engine.swarm = settled_swarm_of(&field, &engine.layout);
    engine.ghosts.clear();
    engine.morph_at = f64::NEG_INFINITY;
}

fn is_morphing(engine: &Engine, now: f64) -> bool {
    let since_morph = now - engine.morph_at;
    since_morph < MORPH_MS + MORPH_SWEEP_MS
}

fn is_pointer_moving(engine: &Engine, now: f64) -> bool {
    let Some(pointer) = engine.pointer else {
        return false;
    };
    now - pointer.moved_at < POINTER_SETTLED_MS
}

fn is_busy_at(engine: &Engine, now: f64) -> bool {
    let is_moving_pointer = is_pointer_moving(engine, now);
    let has_ripples = !engine.ripples.is_empty();
    let is_reforming = is_morphing(engine, now);
    is_reforming || has_ripples || is_moving_pointer
}

fn is_ripple_alive(ripple: &Ripple, now: f64) -> bool {
    let age = now - ripple.started_at;
    age <= RIPPLE_LIFE_MS
}

fn draw(engine: &mut Engine, now: f64) {
    let Some(pen) = &engine.pen else {
        return;
    };
    let Some(atlas) = &engine.atlas else {
        return;
    };
    let ratio = engine.backing_ratio;
    pen.call("setTransform", &[ratio, 0.0, 0.0, ratio, 0.0, 0.0]);
    pen.call(
        "clearRect",
        &[0.0, 0.0, engine.layout.width, engine.layout.height],
    );
    engine.ripples.retain(|ripple| is_ripple_alive(ripple, now));
    let fading = 1.0 - (now - engine.ghosts_at) / GHOST_FADE_MS;
    if fading <= 0.0 {
        engine.ghosts.clear();
    }
    for ghost in &engine.ghosts {
        draw_glyph(pen, atlas, ghost.light, fading, ghost.x, ghost.y);
    }
    let since_morph = now - engine.morph_at;
    let is_moving = !engine.is_still;
    for traveller in &engine.swarm {
        let spot = spot_of(traveller, since_morph);
        let centre_x = spot.x + CELL_W / 2.0;
        let centre_y = spot.y + CELL_H / 2.0;
        let mut light = spot.light;
        light += pointer_glow_at(engine.pointer, centre_x, centre_y);
        if is_moving {
            let turns = engine.shimmer_seconds * SHIMMER_HERTZ * TAU + traveller.phase;
            let wave = turns.sin();
            light += SHIMMER * wave;
            light += sweep_at(engine.shimmer_seconds, spot.x, spot.y, &engine.layout);
            light += ripple_at(&engine.ripples, now, centre_x, centre_y);
        }
        draw_glyph(pen, atlas, light, 1.0, spot.x, spot.y);
    }
    pen.set_number("globalAlpha", 1.0);
}

fn clear_pending(engine: &mut Engine) {
    let frame = engine.frame.take();
    if let Some(frame) = frame {
        frame.cancel();
    }
    let timer = engine.timer.take();
    if let Some(timer) = timer {
        timer.clear();
    }
}

fn request_tick(shared: &SharedEngine) {
    let again = Rc::clone(shared);
    let requested = request_animation_frame_with_handle(move || tick(&again));
    shared.borrow_mut().frame = requested.ok();
}

fn ask_for_frame(shared: &SharedEngine) {
    shared.borrow_mut().timer = None;
    request_tick(shared);
}

fn schedule_in(shared: &SharedEngine, wait: f64) {
    let stale = shared.borrow_mut().timer.take();
    if let Some(stale) = stale {
        stale.clear();
    }
    let again = Rc::clone(shared);
    let delay = Duration::from_secs_f64(wait / 1000.0);
    let scheduled = set_timeout_with_handle(move || ask_for_frame(&again), delay);
    shared.borrow_mut().timer = scheduled.ok();
}

/// Draws the frame at `now`, and gives how long to wait for the next one
/// while the art plays.
fn advance(engine: &mut Engine, now: f64) -> Option<f64> {
    engine.frame = None;
    let elapsed = (now - engine.last_frame_at).max(0.0);
    engine.last_frame_at = now;
    let counted = elapsed.min(LONGEST_STEP_MS);
    engine.shimmer_seconds += counted / 1000.0;
    draw(engine, now);
    if !engine.is_playing {
        return None;
    }
    let is_busy = is_busy_at(engine, now);
    Some(frame_wait_of(is_busy))
}

fn tick(shared: &SharedEngine) {
    let now = now_of();
    let wait = advance(&mut shared.borrow_mut(), now);
    if let Some(wait) = wait {
        schedule_in(shared, wait);
    }
}

fn restart_clock(engine: &mut Engine) {
    clear_pending(engine);
    engine.last_frame_at = now_of();
}

fn start(shared: &SharedEngine) {
    restart_clock(&mut shared.borrow_mut());
    request_tick(shared);
}

/// How long until the next frame the cap allows, or nothing when a frame
/// is already on its way.
fn wake_wait_of(engine: &Engine) -> Option<f64> {
    if engine.frame.is_some() {
        return None;
    }
    let since_frame = now_of() - engine.last_frame_at;
    let wait = BUSY_FRAME_MS - since_frame;
    Some(wait.max(0.0))
}

/// Something changed: the next frame comes as soon as the cap allows, so a
/// pointer moving at the rate of the screen draws thirty frames a second
/// at most, the still frame of reduced motion too.
fn wake(shared: &SharedEngine) {
    let wait = wake_wait_of(&shared.borrow());
    if let Some(wait) = wait {
        schedule_in(shared, wait);
    }
}

fn refit(engine: &mut Engine) {
    engine.layout = host_layout_of(&engine.host);
    size_canvas(engine);
    rebuild_atlas(engine);
    settle(engine);
}

fn relayout(shared: &SharedEngine) {
    refit(&mut shared.borrow_mut());
    wake(shared);
}

fn repaint(shared: &SharedEngine) {
    rebuild_atlas(&mut shared.borrow_mut());
    wake(shared);
}

/// Sends the characters to the cells of `next`, or settles them there at
/// once under reduced motion. False when the shape is the same.
fn reshape(engine: &mut Engine, next: GlyphShape) -> bool {
    let next_key = shape_key_of(next);
    if next_key == engine.shape_key {
        return false;
    }
    engine.shape = next;
    engine.shape_key = next_key;
    if engine.is_still {
        settle(engine);
        return true;
    }
    let now = now_of();
    let field = field_for_shape(engine);
    let since_morph = now - engine.morph_at;
    let morphed = morphed_swarm_of(&engine.swarm, since_morph, &field, &engine.layout);
    engine.swarm = morphed.swarm;
    engine.ghosts = morphed.ghosts;
    engine.morph_at = now;
    engine.ghosts_at = now;
    true
}

fn set_shape(shared: &SharedEngine, next: GlyphShape) {
    let is_changed = reshape(&mut shared.borrow_mut(), next);
    if is_changed {
        wake(shared);
    }
}

/// True when the frames start again.
fn switch_playing(engine: &mut Engine, next: bool) -> bool {
    if next == engine.is_playing {
        return false;
    }
    engine.is_playing = next;
    if next {
        return true;
    }
    clear_pending(engine);
    false
}

/// The engine is born with the first value, so hearing it again must not
/// cancel the frame it asked for.
fn set_playing(shared: &SharedEngine, next: bool) {
    let should_start = switch_playing(&mut shared.borrow_mut(), next);
    if should_start {
        start(shared);
    }
}

fn point_at(shared: &SharedEngine, x: f64, y: f64) {
    let moved_at = now_of();
    shared.borrow_mut().pointer = Some(Pointer { x, y, moved_at });
    wake(shared);
}

fn release(shared: &SharedEngine) {
    shared.borrow_mut().pointer = None;
    wake(shared);
}

fn ripple(shared: &SharedEngine, x: f64, y: f64) {
    if shared.borrow().is_still {
        return;
    }
    let started_at = now_of();
    shared
        .borrow_mut()
        .ripples
        .push(Ripple { x, y, started_at });
    wake(shared);
}

/// A point given in shares of the art, in pixels of its box.
fn place_of(shared: &SharedEngine, across: f64, down: f64) -> (f64, f64) {
    let engine = shared.borrow();
    let width = f64::from(engine.host.client_width());
    let height = f64::from(engine.host.client_height());
    (across * width, down * height)
}

/// Where a pointer event lands in the box of the art.
fn place_of_event(shared: &SharedEngine, event: &PointerEvent) -> (f64, f64) {
    let engine = shared.borrow();
    let rect = engine.host.get_bounding_client_rect();
    let x = f64::from(event.client_x()) - rect.left();
    let y = f64::from(event.client_y()) - rect.top();
    (x, y)
}

fn engine_of(
    canvas: HtmlCanvasElement,
    host: HtmlElement,
    overlay: HtmlElement,
    shape: GlyphShape,
    is_still: bool,
    is_playing: bool,
) -> Engine {
    let pen = pen_of(&canvas);
    let glyphs = DEFAULT_RAMP.chars().map(String::from).collect();
    let layout = host_layout_of(&host);
    Engine {
        canvas,
        host,
        overlay,
        pen,
        is_still,
        glyphs,
        ripples: Vec::new(),
        shape,
        shape_key: shape_key_of(shape),
        is_playing,
        layout,
        backing_ratio: pixel_ratio_of(),
        swarm: Vec::new(),
        ghosts: Vec::new(),
        atlas: None,
        pointer: None,
        morph_at: f64::NEG_INFINITY,
        ghosts_at: f64::NEG_INFINITY,
        shimmer_seconds: 0.0,
        last_frame_at: 0.0,
        frame: None,
        timer: None,
    }
}

/// The engine while the art is on the page, with what watches its box and
/// the theme: dropping it stops its frames and its watchers.
struct GlyphRun {
    shared: SharedEngine,
    resizer: ResizeObserver,
    _on_resize: Closure<dyn Fn()>,
    theme: Option<MutationObserver>,
    _on_theme: Closure<dyn Fn()>,
}

impl GlyphRun {
    fn start(
        canvas: HtmlCanvasElement,
        host: HtmlElement,
        overlay: HtmlElement,
        shape: GlyphShape,
        is_still: bool,
        is_playing: bool,
    ) -> Option<Self> {
        let engine = engine_of(canvas, host, overlay, shape, is_still, is_playing);
        let shared = Rc::new(RefCell::new(engine));
        let resized = Rc::clone(&shared);
        let on_resize = Closure::<dyn Fn()>::new(move || relayout(&resized));
        let callback = on_resize.as_ref().unchecked_ref();
        let resizer = ResizeObserver::new(callback).ok()?;
        let watched = shared.borrow().host.clone();
        resizer.observe(&watched);
        let themed = Rc::clone(&shared);
        let on_theme = Closure::<dyn Fn()>::new(move || repaint(&themed));
        let theme = theme_watch_of(&on_theme);
        relayout(&shared);
        Some(Self {
            shared,
            resizer,
            _on_resize: on_resize,
            theme,
            _on_theme: on_theme,
        })
    }
}

impl Drop for GlyphRun {
    fn drop(&mut self) {
        let engine = self.shared.try_borrow_mut();
        if let Ok(mut engine) = engine {
            clear_pending(&mut engine);
        }
        self.resizer.disconnect();
        if let Some(theme) = &self.theme {
            theme.disconnect();
        }
    }
}

fn shared_of(run: &Option<GlyphRun>) -> Option<SharedEngine> {
    let run = run.as_ref()?;
    Some(Rc::clone(&run.shared))
}

/// Lights the art from outside, for a demonstration: React's imperative
/// handle. It holds the engine while the art shows.
#[derive(Clone, Copy)]
struct GlyphArtHandle {
    run: StoredValue<Option<GlyphRun>, LocalStorage>,
}

impl GlyphArtHandle {
    fn new() -> Self {
        let run = StoredValue::new_local(None);
        Self { run }
    }

    fn engine(&self) -> Option<SharedEngine> {
        let found = self.run.try_with_value(shared_of);
        found.flatten()
    }

    /// Lights the characters around a point given in shares of the art, as
    /// a pointer there would.
    fn point_at(&self, across: f64, down: f64) {
        let Some(shared) = self.engine() else {
            return;
        };
        let (x, y) = place_of(&shared, across, down);
        point_at(&shared, x, y);
    }

    fn release(&self) {
        let Some(shared) = self.engine() else {
            return;
        };
        release(&shared);
    }

    /// Sends a ripple from a point given in shares of the art.
    fn ripple(&self, across: f64, down: f64) {
        let Some(shared) = self.engine() else {
            return;
        };
        let (x, y) = place_of(&shared, across, down);
        ripple(&shared, x, y);
    }
}

fn point_from_event(handle: GlyphArtHandle, event: &PointerEvent) {
    if event.pointer_type() == TOUCH {
        return;
    }
    let Some(shared) = handle.engine() else {
        return;
    };
    let (x, y) = place_of_event(&shared, event);
    point_at(&shared, x, y);
}

fn ripple_from_press(handle: GlyphArtHandle, event: &PointerEvent) {
    let Some(shared) = handle.engine() else {
        return;
    };
    let (x, y) = place_of_event(&shared, event);
    ripple(&shared, x, y);
}

fn role_of(shape: GlyphShape) -> Option<&'static str> {
    let GlyphShape::Icon { .. } = shape else {
        return None;
    };
    Some("img")
}

fn label_of(shape: GlyphShape) -> Option<&'static str> {
    let GlyphShape::Icon { label, .. } = shape else {
        return None;
    };
    Some(label)
}

fn word_of(shape: GlyphShape) -> &'static str {
    let GlyphShape::Word { text } = shape else {
        return "";
    };
    text
}

fn canvas_class_of(shape: GlyphShape) -> &'static str {
    let GlyphShape::Word { .. } = shape else {
        return ICON_CANVAS_CLASS;
    };
    WORD_CANVAS_CLASS
}

/// A word or an icon drawn in characters on one canvas, lit from the top
/// left: slopes that face the light take dense characters in the brand
/// ink, slopes in shade take faint ones, and a band of light crosses it
/// now and then. A new shape sends the characters travelling to their new
/// cells; the pointer lights the characters near it and a press sends a
/// ripple. A word stays in the page as text that can be selected and read;
/// an icon is read by its label.
#[component]
fn GlyphArt(#[prop(into)] shape: Signal<GlyphShape>, handle: GlyphArtHandle) -> impl IntoView {
    let seen = use_play_while_seen::<Div>();
    let host_ref = seen.node_ref;
    let is_playing = seen.is_playing;
    let is_still = seen.is_still;
    let canvas_ref = NodeRef::<Canvas>::new();
    let overlay_ref = NodeRef::<Span>::new();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let still = is_still.get();
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        let Some(host) = host_ref.get() else {
            return;
        };
        let Some(overlay) = overlay_ref.get() else {
            return;
        };
        let current = shape.get_untracked();
        let playing = is_playing.get_untracked();
        let started = GlyphRun::start(canvas, host.into(), overlay.into(), current, still, playing);
        // Setting the new run drops the last one, which stops it.
        handle.run.set_value(started);
    });
    Effect::new(move |_| {
        let next = shape.get();
        let Some(shared) = handle.engine() else {
            return;
        };
        set_shape(&shared, next);
    });
    Effect::new(move |_| {
        let playing = is_playing.get();
        let Some(shared) = handle.engine() else {
            return;
        };
        set_playing(&shared, playing);
    });
    on_cleanup(move || {
        handle.run.try_set_value(None);
    });
    let role = move || role_of(shape.get());
    let label = move || label_of(shape.get());
    let canvas_class = move || canvas_class_of(shape.get());
    let word = move || word_of(shape.get());
    view! {
        <div
            node_ref=host_ref
            role=role
            aria-label=label
            on:pointermove=move |event| point_from_event(handle, &event)
            on:pointerleave=move |_| handle.release()
            on:pointerdown=move |event| ripple_from_press(handle, &event)
            class=ART_CLASS
        >
            <canvas node_ref=canvas_ref aria-hidden="true" class=canvas_class></canvas>
            <span node_ref=overlay_ref class=OVERLAY_CLASS>
                {word}
            </span>
        </div>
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

/// A pointer passing across the middle of the art from left to right.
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

fn play_beat(beat: GlyphBeat, choice: RwSignal<ShapeChoice>, art: GlyphArtHandle) {
    match beat {
        GlyphBeat::Shape(shape) => choice.set(shape),
        GlyphBeat::Ripple { across, down } => art.ripple(across, down),
        GlyphBeat::Point { across, down } => art.point_at(across, down),
        GlyphBeat::Release => art.release(),
    }
}

/// A word, a bolt and a drop drawn in characters that travel from one
/// shape to the next, lit by the pointer and rippled by a press. It shows
/// itself while nobody points at it.
#[component]
pub fn TextEffect04() -> impl IntoView {
    let choice = RwSignal::new(ShapeChoice::Word);
    let art = GlyphArtHandle::new();
    let hover = use_hover();
    let is_hovered = hover.is_hovered();
    let mut steps = Vec::new();
    for (after, beat) in glyph_beats() {
        steps.push(AutoplayStep::new(after, move || {
            play_beat(beat, choice, art)
        }));
    }
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(move || choice.set(ShapeChoice::Word))
        .enabled(Signal::derive(move || !is_hovered.get()));
    let autoplay = use_autoplay::<Div>(steps, options);
    let is_autoplaying = autoplay.is_autoplaying;
    let is_demo_stopped = Memo::new(move |_| {
        let autoplaying = is_autoplaying.get();
        let hovered = is_hovered.get();
        !autoplaying && !hovered
    });
    // A light the demonstration's pointer left on the art goes out once a
    // person takes over.
    Effect::new(move |_| {
        if is_demo_stopped.get() {
            art.release();
        }
    });
    let shape = Signal::derive(move || shape_of(choice.get()));
    let value = Signal::derive(move || value_of(choice.get()));
    let change_choice = Callback::new(move |value: String| choice.set(choice_of(&value)));
    view! {
        <div node_ref=autoplay.node_ref class="flex w-full max-w-[36rem] flex-col items-center gap-4">
            <div
                class="w-full"
                on:pointerenter=move |event| hover.starts(&event)
                on:pointerleave=move |_| hover.ends()
            >
                <GlyphArt handle=art shape=shape />
            </div>
            <Segments value=value segments=choices() on_value_change=change_choice label="Shape" />
        </div>
    }
}

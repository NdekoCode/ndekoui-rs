use std::cell::RefCell;
use std::rc::Rc;

use leptos::html::Section;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::HtmlCanvasElement;
use leptos::web_sys::js_sys::{Array, Function, Reflect, Uint8ClampedArray};

use super::parts::demo_band::{BandAlign, DemoBand};
use super::parts::frame_loop::{AT_REST, NEXT_FRAME, clock_now};
use super::parts::hue::DEFAULT_HUE;
use super::parts::math::{clamp, smoothstep, towards};
use super::parts::seeded::random_of;
use super::parts::stage::{Scene, SharedScene};
use super::parts::stage_canvas::{StageCanvas, use_stage_handle};
use super::parts::surface::{Inks, Pen, Surface, wipe_surface};
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, pressed_solid_of, use_press};
use crate::components::ui::button::Button;

const DEFAULT_SQUARE: f64 = 4.0;

const DEFAULT_GAP: f64 = 4.0;

/// A square outside the word never gets darker than this: the grid stays a
/// texture behind text.
const DEFAULT_CEILING: f64 = 0.3;

/// A square of the word sits between these two, so the word reads by
/// opacity alone.
const WORD_FLOOR: f64 = 0.55;

const WORD_CEILING: f64 = 0.9;

const FLICKER_MS: f64 = 520.0;

/// The share of the squares that start a flicker each second: a few at a
/// time.
const FLICKER_RATE: f64 = 0.04;

/// A new word surfaces over this long: each of its squares starts at its
/// own moment.
const WORD_SPREAD_MS: f64 = 700.0;

/// The word is set this tall, as a share of the rows, and narrowed to fit
/// this share of the columns.
const WORD_HEIGHT_SHARE: f64 = 0.44;

const WORD_WIDTH_SHARE: f64 = 0.86;

const WORD_WEIGHT: u32 = 600;

/// How much ink a pixel of the word needs for its square to belong to the
/// word, out of 255.
const INK_THRESHOLD: u8 = 110;

const ALPHA_OFFSET: usize = 3;

const CHANNELS: usize = 4;

/// Below this a square is not drawn at all.
const FAINT: f64 = 0.004;

const SEED: u32 = 20_261_112;

const SANS_SERIF: &str = "sans-serif";

#[derive(Clone, Copy)]
struct GridOptions {
    size: f64,
    gap: f64,
    max_opacity: f64,
    word_at: f64,
}

/// The squares, the level each one shows, and the flickers on their way.
struct Grid {
    square: f64,
    gap: f64,
    pitch: f64,
    /// The margin wiped around a square, so no rim is left on a screen of
    /// uneven density.
    bleed: f64,
    ceiling: f64,
    word_at: f64,
    is_still: bool,
    inks: Inks,
    family: String,
    columns: usize,
    rows: usize,
    offset_x: f64,
    offset_y: f64,
    level: Vec<f64>,
    from: Vec<f64>,
    to: Vec<f64>,
    starts_at: Vec<f64>,
    is_busy: Vec<bool>,
    /// The squares in the middle of a flicker, packed at the start of the
    /// list.
    busy: Vec<usize>,
    busy_count: usize,
    is_word: Vec<bool>,
    word: String,
    has_shown_word: bool,
    /// Flickers owed by the rate and not started yet: the rate rarely gives
    /// a whole number a frame.
    owed: f64,
    random: Box<dyn FnMut() -> f64>,
}

fn whole_pixels_of(length: f64) -> f64 {
    let rounded = length.round();
    rounded.max(1.0)
}

fn grid_of(options: GridOptions) -> Grid {
    let square = whole_pixels_of(options.size);
    let space = whole_pixels_of(options.gap);
    let half_space = space / 2.0;
    Grid {
        square,
        gap: space,
        pitch: square + space,
        bleed: half_space.min(1.0),
        ceiling: clamp(options.max_opacity, 0.0, 1.0),
        word_at: clamp(options.word_at, 0.0, 1.0),
        is_still: false,
        inks: Inks::default(),
        family: SANS_SERIF.to_string(),
        columns: 0,
        rows: 0,
        offset_x: 0.0,
        offset_y: 0.0,
        level: Vec::new(),
        from: Vec::new(),
        to: Vec::new(),
        starts_at: Vec::new(),
        is_busy: Vec::new(),
        busy: Vec::new(),
        busy_count: 0,
        is_word: Vec::new(),
        word: String::new(),
        has_shown_word: false,
        owed: 0.0,
        random: Box::new(random_of(SEED)),
    }
}

/// A level for one square: high inside the word, low and mostly dim
/// outside it.
fn level_for(grid: &mut Grid, index: usize) -> f64 {
    let roll = (grid.random)();
    let is_in_word = grid.is_word[index];
    if is_in_word {
        let span = WORD_CEILING - WORD_FLOOR;
        let lift = roll * span;
        return WORD_FLOOR + lift;
    }
    let dim = roll * roll;
    dim * grid.ceiling
}

fn font_of(grid: &Grid, pixels: f64) -> String {
    format!("{WORD_WEIGHT} {pixels}px {}", grid.family)
}

fn set_text(pen: &JsValue, property: &str, value: &str) {
    let key = JsValue::from_str(property);
    let value = JsValue::from_str(value);
    let _ = Reflect::set(pen, &key, &value);
}

/// Calls the method `name` of `pen` with `arguments`.
fn call(pen: &JsValue, name: &str, arguments: &Array) -> Option<JsValue> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(pen, &key).ok()?;
    let method: Function = found.dyn_into().ok()?;
    method.apply(pen, arguments).ok()
}

fn numbers_of(values: &[f64]) -> Array {
    let arguments = Array::new();
    for value in values {
        let argument = JsValue::from_f64(*value);
        arguments.push(&argument);
    }
    arguments
}

/// The 2D context of a sheet `columns` pixels wide and `rows` tall.
fn sheet_pen_of(columns: usize, rows: usize) -> Option<JsValue> {
    let sheet = document().create_element("canvas").ok()?;
    let sheet: HtmlCanvasElement = sheet.dyn_into().ok()?;
    sheet.set_width(columns as u32);
    sheet.set_height(rows as u32);
    let context = sheet.get_context("2d").ok().flatten()?;
    Some(JsValue::from(context))
}

fn text_width_of(pen: &JsValue, word: &str) -> f64 {
    let text = JsValue::from_str(word);
    let arguments = Array::of1(&text);
    let measured = call(pen, "measureText", &arguments);
    let Some(measured) = measured else {
        return 0.0;
    };
    let key = JsValue::from_str("width");
    let width = Reflect::get(&measured, &key).ok();
    let width = width.and_then(|width| width.as_f64());
    width.unwrap_or_default()
}

fn fill_text(pen: &JsValue, word: &str, x: f64, y: f64) {
    let text = JsValue::from_str(word);
    let across = JsValue::from_f64(x);
    let down = JsValue::from_f64(y);
    let arguments = Array::of3(&text, &across, &down);
    let _ = call(pen, "fillText", &arguments);
}

/// The channels of every pixel of the sheet, four a pixel.
fn pixels_of(pen: &JsValue, columns: usize, rows: usize) -> Vec<u8> {
    let width = columns as f64;
    let height = rows as f64;
    let arguments = numbers_of(&[0.0, 0.0, width, height]);
    let image = call(pen, "getImageData", &arguments);
    let Some(image) = image else {
        return Vec::new();
    };
    let key = JsValue::from_str("data");
    let data = Reflect::get(&image, &key).ok();
    let Some(data) = data else {
        return Vec::new();
    };
    let pixels: Uint8ClampedArray = data.unchecked_into();
    pixels.to_vec()
}

/// The word, as one pixel a square: it is drawn as text on a sheet as
/// large as the grid, in the face the canvas inherits, and a square belongs
/// to the word where its pixel took enough ink.
fn read_word(grid: &Grid) -> Vec<bool> {
    let columns = grid.columns;
    let rows = grid.rows;
    let count = columns * rows;
    let mut mask = vec![false; count];
    let has_no_word = grid.word.is_empty();
    let is_empty = count == 0;
    if has_no_word || is_empty {
        return mask;
    }
    let Some(pen) = sheet_pen_of(columns, rows) else {
        return mask;
    };
    let tallest = rows as f64 * WORD_HEIGHT_SHARE;
    let widest = columns as f64 * WORD_WIDTH_SHARE;
    let centre_x = columns as f64 / 2.0;
    let centre_y = rows as f64 * grid.word_at;
    let tallest_font = font_of(grid, tallest);
    set_text(&pen, "font", &tallest_font);
    let measured = text_width_of(&pen, &grid.word);
    let width = measured.max(1.0);
    let room = widest / width;
    let fit = room.min(1.0);
    let fitted = tallest * fit;
    let fitted_font = font_of(grid, fitted);
    set_text(&pen, "font", &fitted_font);
    set_text(&pen, "textAlign", "center");
    set_text(&pen, "textBaseline", "middle");
    fill_text(&pen, &grid.word, centre_x, centre_y);
    let pixels = pixels_of(&pen, columns, rows);
    for (index, square) in mask.iter_mut().enumerate() {
        let first_channel = index * CHANNELS;
        let alpha_at = first_channel + ALPHA_OFFSET;
        let alpha = pixels.get(alpha_at).copied().unwrap_or_default();
        *square = alpha > INK_THRESHOLD;
    }
    mask
}

/// Starts a square on its way to a new level. A square already on its way
/// heads for the new one.
fn begin_flicker(grid: &mut Grid, index: usize, starts_at: f64) {
    grid.from[index] = grid.level[index];
    grid.to[index] = level_for(grid, index);
    grid.starts_at[index] = starts_at;
    let is_listed = grid.is_busy[index];
    if is_listed {
        return;
    }
    grid.is_busy[index] = true;
    grid.busy[grid.busy_count] = index;
    grid.busy_count += 1;
}

fn settle_levels(grid: &mut Grid) {
    for index in 0..grid.level.len() {
        grid.level[index] = level_for(grid, index);
    }
    grid.busy_count = 0;
    grid.is_busy.fill(false);
}

/// The squares that enter or leave the word change level. The first word,
/// and any word under reduced motion, is there at once. A later word
/// surfaces: each square starts at its own moment.
fn take_word(grid: &mut Grid, now: f64) {
    let mask = read_word(grid);
    let is_at_once = grid.is_still || !grid.has_shown_word;
    grid.has_shown_word = true;
    for (index, is_in_word) in mask.into_iter().enumerate() {
        let has_changed = is_in_word != grid.is_word[index];
        grid.is_word[index] = is_in_word;
        if has_changed && is_at_once {
            grid.level[index] = level_for(grid, index);
        }
        if has_changed && !is_at_once {
            let roll = (grid.random)();
            let delay = roll * WORD_SPREAD_MS;
            let starts_at = now + delay;
            begin_flicker(grid, index, starts_at);
        }
    }
}

fn count_along(length: f64, grid: &Grid) -> usize {
    let roomy = length + grid.gap;
    let count = roomy / grid.pitch;
    let count = count.floor();
    count.max(0.0) as usize
}

/// The grid is centred in the box on whole pixels, so every square has
/// crisp edges.
fn offset_of(length: f64, count: usize, grid: &Grid) -> f64 {
    let pitched = count as f64 * grid.pitch;
    let spanned = pitched - grid.gap;
    let spare = length - spanned;
    let half = spare / 2.0;
    half.floor()
}

fn family_of(surface: &Surface) -> String {
    let style = window().get_computed_style(&surface.canvas).ok().flatten();
    let Some(style) = style else {
        return SANS_SERIF.to_string();
    };
    style.get_property_value("font-family").unwrap_or_default()
}

fn lay_grid(grid: &mut Grid, surface: &Surface, is_still: bool) {
    let columns = count_along(surface.width, grid);
    let rows = count_along(surface.height, grid);
    let count = columns * rows;
    grid.columns = columns;
    grid.rows = rows;
    grid.offset_x = offset_of(surface.width, columns, grid);
    grid.offset_y = offset_of(surface.height, rows, grid);
    grid.is_still = is_still;
    grid.family = family_of(surface);
    grid.level = vec![0.0; count];
    grid.from = vec![0.0; count];
    grid.to = vec![0.0; count];
    grid.starts_at = vec![0.0; count];
    grid.is_busy = vec![false; count];
    grid.busy = vec![0; count];
    grid.busy_count = 0;
    grid.owed = 0.0;
    grid.random = Box::new(random_of(SEED));
    grid.is_word = read_word(grid);
    settle_levels(grid);
}

fn paint_square(pen: &Pen, grid: &Grid, index: usize) {
    let column = index % grid.columns;
    let row = index / grid.columns;
    let across = column as f64 * grid.pitch;
    let down = row as f64 * grid.pitch;
    let x = grid.offset_x + across;
    let y = grid.offset_y + down;
    let rim = grid.bleed * 2.0;
    let wiped = grid.square + rim;
    let wiped_x = x - grid.bleed;
    let wiped_y = y - grid.bleed;
    pen.clear_rect(wiped_x, wiped_y, wiped, wiped);
    let level = grid.level[index];
    if level < FAINT {
        return;
    }
    pen.set_alpha(level);
    pen.fill_rect(x, y, grid.square, grid.square);
}

fn draw_grid(grid: &Grid, surface: &Surface) {
    let pen = &surface.pen;
    wipe_surface(surface);
    pen.set_fill(&grid.inks.hue);
    for index in 0..grid.level.len() {
        paint_square(pen, grid, index);
    }
}

/// A few squares, picked at random, start towards a new level. One
/// already on its way is left alone.
fn start_flickers(grid: &mut Grid, seconds: f64, now: f64) {
    let count = grid.level.len();
    let per_second = count as f64 * FLICKER_RATE;
    grid.owed += per_second * seconds;
    while grid.owed >= 1.0 {
        grid.owed -= 1.0;
        let roll = (grid.random)();
        let spread = roll * count as f64;
        let pick = spread.floor() as usize;
        let is_free = !grid.is_busy[pick];
        if is_free {
            begin_flicker(grid, pick, now);
        }
    }
}

/// Moves one square along its flicker and draws it. It answers whether the
/// flicker has ended.
fn advance_square(pen: &Pen, grid: &mut Grid, index: usize, now: f64) -> bool {
    let age = now - grid.starts_at[index];
    if age < 0.0 {
        return false;
    }
    let share = age / FLICKER_MS;
    let progress = share.min(1.0);
    let eased = smoothstep(0.0, 1.0, progress);
    grid.level[index] = towards(grid.from[index], grid.to[index], eased);
    paint_square(pen, grid, index);
    progress == 1.0
}

/// Only the squares in the middle of a flicker are drawn. One that has
/// ended leaves the list.
fn advance_flickers(pen: &Pen, grid: &mut Grid, now: f64) {
    let mut slot = 0;
    while slot < grid.busy_count {
        let index = grid.busy[slot];
        let has_ended = advance_square(pen, grid, index, now);
        if has_ended {
            let last = grid.busy_count - 1;
            grid.is_busy[index] = false;
            grid.busy[slot] = grid.busy[last];
            grid.busy_count = last;
        }
        if !has_ended {
            slot += 1;
        }
    }
}

fn step_grid(grid: &mut Grid, surface: &Surface, seconds: f64, now: f64) -> f64 {
    if grid.is_still {
        return AT_REST;
    }
    surface.pen.set_fill(&grid.inks.hue);
    start_flickers(grid, seconds, now);
    advance_flickers(&surface.pen, grid, now);
    NEXT_FRAME
}

impl Grid {
    fn set_word(&mut self, word: &str) {
        let is_same_word = word == self.word;
        if is_same_word {
            return;
        }
        self.word = word.to_string();
        let now = clock_now();
        take_word(self, now);
    }
}

impl Scene for Grid {
    fn ink(&mut self, inks: &Inks) {
        self.inks = inks.clone();
    }

    fn fit(&mut self, surface: &Surface, is_still: bool) {
        lay_grid(self, surface, is_still);
    }

    fn draw(&mut self, surface: &Surface) {
        draw_grid(self, surface);
    }

    fn step(&mut self, surface: &Surface, seconds: f64, now: f64) -> f64 {
        step_grid(self, surface, seconds, now)
    }
}

const WORDS: [&str; 3] = ["ndeko", "quiet", "fields"];

/// The word sits above the middle of the band, clear of the headline at
/// its foot.
const WORD_AT: f64 = 0.38;

const WORD_HOLD_MS: f64 = 3600.0;

/// The control the demonstration presses.
const NEXT: &str = "next";

fn word_of(round: usize) -> &'static str {
    let index = round % WORDS.len();
    WORDS[index]
}

/// A grid where a new word surfaces square by square, with a button that
/// sets the next word. The band presses it while nobody else does.
#[component]
pub fn Background05() -> impl IntoView {
    let round = RwSignal::new(0_usize);
    let (pressed, press) = use_press::<&'static str>();
    let word = Signal::derive(move || word_of(round.get()).to_string());
    let show_next_word = move || round.update(|current| *current += 1);
    let lead = PRESS_LEAD_MS as f64;
    let steps = vec![
        AutoplayStep::new(WORD_HOLD_MS, move || press.run(NEXT)),
        AutoplayStep::new(lead, show_next_word),
    ];
    let options = AutoplayOptions::new().loop_after(0.0);
    let autoplay = use_autoplay::<Section>(steps, options);
    let button_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(NEXT);
        pressed_solid_of(is_pressed).to_string()
    });
    view! {
        <DemoBand
            node_ref=autoplay.node_ref
            align=BandAlign::End
            title="A word surfaces from the grid"
            background=move || view! { <FlickeringGrid word=word word_at=WORD_AT /> }
        >
            <Button on_click=move |_| show_next_word() class=button_class>
                "Next word"
            </Button>
        </DemoBand>
    }
}

/// A grid of small squares that flicker under a low ceiling, a few at a
/// time, on one canvas. A word can be set into it: its squares sit higher,
/// and a new word surfaces square by square. Only the squares in the
/// middle of a flicker are drawn. It fills its parent, which must be
/// positioned. Under reduced motion the grid stands still, the word in it.
#[component]
fn FlickeringGrid(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Any colour token, such as `var(--primary)` or `var(--series-2)`. The
    /// squares wear it.
    #[prop(into, default = Signal::stored(DEFAULT_HUE.to_string()))]
    hue: Signal<String>,
    /// The side of a square, in pixels.
    #[prop(default = DEFAULT_SQUARE)]
    size: f64,
    /// The space between two squares, in pixels.
    #[prop(default = DEFAULT_GAP)]
    gap: f64,
    /// The darkest a square outside the word gets, from 0 to 1.
    #[prop(default = DEFAULT_CEILING)]
    max_opacity: f64,
    /// A word whose squares sit higher than the rest. It reads by opacity
    /// alone.
    #[prop(into, default = Signal::stored(String::new()))]
    word: Signal<String>,
    /// Where the middle of the word sits down the grid, from 0 at the top
    /// to 1 at the bottom.
    #[prop(default = 0.5)]
    word_at: f64,
) -> impl IntoView {
    let options = GridOptions {
        size,
        gap,
        max_opacity,
        word_at,
    };
    let grid = Rc::new(RefCell::new(grid_of(options)));
    let scene: SharedScene = grid.clone();
    let stage = use_stage_handle();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let shown = word.get();
        grid.borrow_mut().set_word(&shown);
        stage.refresh();
    });
    view! { <StageCanvas scene=scene hue=hue class=class handle=stage /> }
}

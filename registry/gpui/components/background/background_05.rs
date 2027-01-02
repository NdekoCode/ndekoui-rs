use gpui::{Size, point, size};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::raster::{DRAWN_FAMILY, alphas_of, fitted_font_size};
use ndekoui_gpui::stage::{Pace, Pen, Scene, Stage};
use ndekoui_gpui::time::now_ms;

use super::parts::demo_band::{BandAlign, DemoBand};
use super::parts::hue::default_hue;
use super::parts::math::{clamp, smoothstep, towards};
use super::parts::seeded::Seeded;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, pressed_solid_of, use_press};
use crate::components::ui::button::Button;

const WORD_FLOOR: f64 = 0.55;

const WORD_CEILING: f64 = 0.9;

const FLICKER_MS: f64 = 520.0;

const FLICKER_RATE: f64 = 0.04;

const WORD_SPREAD_MS: f64 = 700.0;

const WORD_HEIGHT_SHARE: f64 = 0.44;

const WORD_WIDTH_SHARE: f64 = 0.86;

const WORD_WEIGHT: &str = "600";

const INK_THRESHOLD: u8 = 110;

const FAINT: f64 = 0.004;

const SEED: u32 = 20_261_112;

const WORDS: [&str; 3] = ["ndeko", "quiet", "fields"];

const WORD_HOLD_MS: f64 = 3600.0;

const NEXT: &str = "next";

#[derive(Clone, Copy)]
struct GridOptions {
    square: f64,
    gap: f64,
    ceiling: f64,
    /// Where the word stands, from the top to the bottom.
    word_at: f64,
}

const GRID: GridOptions = GridOptions {
    square: 4.0,
    gap: 4.0,
    ceiling: 0.3,
    word_at: 0.38,
};

#[derive(Clone, Copy, Default)]
struct Square {
    level: f64,
    from: f64,
    to: f64,
    starts_at: f64,
    is_busy: bool,
    is_in_word: bool,
}

struct FlickeringGrid {
    options: GridOptions,
    is_still: bool,
    columns: usize,
    rows: usize,
    offset_x: f64,
    offset_y: f64,
    squares: Vec<Square>,
    busy: Vec<usize>,
    word: &'static str,
    /// The word is read from a drawing, which only a paint can make.
    is_word_unread: bool,
    has_shown_word: bool,
    owed: f64,
    random: Seeded,
}

fn count_along(length: f64, options: GridOptions) -> usize {
    let pitch = options.square + options.gap;
    let count = (length + options.gap) / pitch;
    count.floor().max(0.0) as usize
}

fn offset_of(length: f64, count: usize, options: GridOptions) -> f64 {
    let pitch = options.square + options.gap;
    let spanned = count as f64 * pitch - options.gap;
    let spare = length - spanned;
    (spare / 2.0).floor()
}

/// Which squares the word covers.
fn squares_of(word: &str, columns: usize, rows: usize, word_at: f64, cx: &App) -> Vec<bool> {
    let nothing = vec![false; columns * rows];
    if word.is_empty() {
        return nothing;
    }
    let width = columns as f64;
    let height = rows as f64;
    let tallest = height * WORD_HEIGHT_SHARE;
    let widest = width * WORD_WIDTH_SHARE;
    let font_size = fitted_font_size(word, WORD_WEIGHT, tallest, widest, cx);
    let x = width / 2.0;
    let y = height * word_at;
    let drawing = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{columns}" height="{rows}"><text x="{x}" y="{y}" font-family="{DRAWN_FAMILY}" font-size="{font_size}" font-weight="{WORD_WEIGHT}" text-anchor="middle" dominant-baseline="central">{word}</text></svg>"#
    );
    let Some(alphas) = alphas_of(&drawing, columns, rows, cx) else {
        return nothing;
    };
    alphas.iter().map(|alpha| *alpha > INK_THRESHOLD).collect()
}

impl FlickeringGrid {
    fn new(options: GridOptions) -> Self {
        Self {
            options,
            is_still: false,
            columns: 0,
            rows: 0,
            offset_x: 0.0,
            offset_y: 0.0,
            squares: Vec::new(),
            busy: Vec::new(),
            word: "",
            is_word_unread: false,
            has_shown_word: false,
            owed: 0.0,
            random: Seeded::new(SEED),
        }
    }

    fn set_word(&mut self, word: &'static str) {
        if self.word == word {
            return;
        }
        self.word = word;
        self.is_word_unread = true;
    }

    fn new_level(&mut self, is_in_word: bool) -> f64 {
        let roll = self.random.next();
        if is_in_word {
            return towards(WORD_FLOOR, WORD_CEILING, roll);
        }
        roll * roll * self.options.ceiling
    }

    fn begin_flicker(&mut self, index: usize, starts_at: f64) {
        let is_in_word = self.squares[index].is_in_word;
        let level = self.new_level(is_in_word);
        let square = &mut self.squares[index];
        square.from = square.level;
        square.to = level;
        square.starts_at = starts_at;
        if !square.is_busy {
            square.is_busy = true;
            self.busy.push(index);
        }
    }

    fn read_word(&mut self, cx: &App) {
        let options = self.options;
        let covered = squares_of(self.word, self.columns, self.rows, options.word_at, cx);
        let is_at_once = self.is_still || !self.has_shown_word;
        let now = now_ms();
        self.is_word_unread = false;
        self.has_shown_word = true;
        for (index, is_in_word) in covered.into_iter().enumerate() {
            let has_changed = self.squares[index].is_in_word != is_in_word;
            if !has_changed {
                continue;
            }
            self.squares[index].is_in_word = is_in_word;
            if is_at_once {
                self.squares[index].level = self.new_level(is_in_word);
                continue;
            }
            let delay = self.random.next() * WORD_SPREAD_MS;
            self.begin_flicker(index, now + delay);
        }
    }

    fn start_flickers(&mut self, seconds: f64, now: f64) {
        let count = self.squares.len() as f64;
        self.owed += count * FLICKER_RATE * seconds;
        while self.owed >= 1.0 {
            self.owed -= 1.0;
            let roll = self.random.next() * count;
            let pick = roll.floor() as usize;
            let is_free = !self.squares[pick].is_busy;
            if is_free {
                self.begin_flicker(pick, now);
            }
        }
    }

    fn advance_flickers(&mut self, now: f64) {
        let squares = &mut self.squares;
        self.busy.retain(|index| {
            let square = &mut squares[*index];
            let age = now - square.starts_at;
            if age < 0.0 {
                return true;
            }
            let progress = (age / FLICKER_MS).min(1.0);
            let eased = smoothstep(0.0, 1.0, progress);
            square.level = towards(square.from, square.to, eased);
            square.is_busy = progress < 1.0;
            square.is_busy
        });
    }
}

impl Scene for FlickeringGrid {
    fn fit(&mut self, room: Size<f64>, is_still: bool) {
        self.is_still = is_still;
        self.columns = count_along(room.width, self.options);
        self.rows = count_along(room.height, self.options);
        self.offset_x = offset_of(room.width, self.columns, self.options);
        self.offset_y = offset_of(room.height, self.rows, self.options);
        self.busy.clear();
        self.owed = 0.0;
        self.random = Seeded::new(SEED);
        let count = self.columns * self.rows;
        self.squares = vec![Square::default(); count];
        for index in 0..count {
            self.squares[index].level = self.new_level(false);
        }
        self.is_word_unread = true;
        self.has_shown_word = false;
    }

    fn step(&mut self, seconds: f64, now: f64) -> Pace {
        if self.is_still {
            return Pace::Rest;
        }
        self.start_flickers(seconds, now);
        self.advance_flickers(now);
        Pace::Frame
    }

    fn paint(&mut self, pen: &mut Pen<'_>) {
        if self.is_word_unread {
            self.read_word(pen.cx);
        }
        let side = self.options.square;
        let pitch = side + self.options.gap;
        pen.together(|pen| {
            for (index, square) in self.squares.iter().enumerate() {
                let level = clamp(square.level, 0.0, 1.0);
                if level < FAINT {
                    continue;
                }
                let column = index % self.columns;
                let row = index / self.columns;
                let x = self.offset_x + column as f64 * pitch;
                let y = self.offset_y + row as f64 * pitch;
                let color = pen.ink.opacity(level as f32);
                pen.rect(point(x, y), size(side, side), 0.0, color);
            }
        });
    }
}

fn word_of(round: usize) -> &'static str {
    let index = round % WORDS.len();
    WORDS[index]
}

pub struct Background05 {
    key: Key,
}

component!(Background05);
ndekoui_gpui::default_new!(Background05);

impl Background05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Background05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let round = use_signal(window, cx, || 0_usize);
        let (pressed, press) = use_press::<&'static str>(window, cx);
        let show_next_word = move || round.with_mut(|round| *round += 1);
        let lead = PRESS_LEAD_MS as f64;
        let autoplay = use_autoplay(
            window,
            cx,
            vec![
                AutoplayStep::new(WORD_HOLD_MS, move || press.call(NEXT)),
                AutoplayStep::new(lead, show_next_word),
            ],
            AutoplayOptions::new().loop_after(0.0),
        );
        let scene = use_hook(window, cx, || CopyValue::new(FlickeringGrid::new(GRID)));
        let word = word_of(round.get());
        scene.with_mut(|scene| scene.set_word(word));
        let is_pressed = pressed.get() == Some(NEXT);
        let hue = Look::new().text_color(default_hue());
        DemoBand::new()
            .align(BandAlign::End)
            .title("A word surfaces from the grid")
            .background(Stage::new(scene).look(hue))
            .probe(autoplay.probe())
            .child(
                Button::new()
                    .on_click(move |_| show_next_word())
                    .look(pressed_solid_of(is_pressed))
                    .child("Next word"),
            )
    }
}

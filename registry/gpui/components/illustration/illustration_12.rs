use gpui::{
    Bounds, Hitbox, HitboxBehavior, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Point, ShapedLine, TextAlign, canvas, fill, point, size,
};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::core::dotted_map_points::{
    DOTTED_MAP_BOUNDS, DOTTED_MAP_HEIGHT, DOTTED_MAP_PATH, DOTTED_MAP_WIDTH,
};
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::parts::geometry::{degrees_of, nearest_angle_of, radians_of};
use super::parts::use_scene_play::use_scene_play;

struct HelloLanguage {
    tag: &'static str,
    name: &'static str,
    endonym: &'static str,
    script: &'static str,
    greeting: &'static str,
    centre: [f64; 2],
}

struct HelloPlace {
    greeting: &'static str,
    location: [f64; 2],
}

const RIM_PX: f64 = 2.0;

const BODY_ALPHA: f32 = 0.04;

const DOT_STEPS: usize = 5;

const DOT_RIM_PX: f64 = 0.7;

const DOT_FRONT_PX: f64 = 1.2;

const DOT_RIM_ALPHA: f64 = 0.1;

const DOT_FRONT_ALPHA: f64 = 0.34;

const MAX_WORDS: usize = 8;

const WORD_PX: f64 = 13.0;

const PICKED_WORD_PX: f64 = 15.0;

const WORD_PAD_PX: f64 = 3.0;

const WORD_GAP_PX: f64 = 4.0;

const WORD_FADE_FROM: f64 = 0.3;

const WORD_FADE_TO: f64 = 0.6;

const WORD_FADE_MS: f64 = 220.0;

const MIN_ALPHA: f64 = 0.01;

/// The ink of a word above and under its baseline, in shares of the font size.
const INK_ASCENT: f64 = 0.76;

const INK_DESCENT: f64 = 0.2;

const TURN_MS: f64 = 950.0;

const ALREADY_THERE: f64 = 0.01;

const MAX_LATITUDE: f64 = 70.0;

const MOMENTUM_DECAY_MS: f64 = 420.0;

const HELD_STILL_MS: f64 = 80.0;

const MIN_SPIN: f64 = 0.002;

const MAX_SPIN: f64 = 0.6;

const MAX_STEP_MS: f64 = 50.0;

/// A direction from the middle of the globe.
#[derive(Clone, Copy)]
struct Vector {
    east: f64,
    north: f64,
    front: f64,
}

fn vector_of(latitude_deg: f64, longitude_deg: f64) -> Vector {
    let latitude = radians_of(latitude_deg);
    let longitude = radians_of(longitude_deg);
    let ring = latitude.cos();
    Vector {
        east: ring * longitude.sin(),
        north: latitude.sin(),
        front: ring * longitude.cos(),
    }
}

/// A row of land dots of the flat map.
struct MapRun {
    column: f64,
    line: f64,
    length: usize,
}

/// Reads `18 0.87h2`, the drawing of one row.
fn map_run_of(drawn: &str) -> Option<MapRun> {
    let (start, length) = drawn.split_once('h')?;
    let (column, line) = start.split_once(' ')?;
    Some(MapRun {
        column: column.parse().ok()?,
        line: line.parse().ok()?,
        length: length.parse().ok()?,
    })
}

fn longitude_of(column: f64) -> f64 {
    let span = DOTTED_MAP_BOUNDS.lng_max - DOTTED_MAP_BOUNDS.lng_min;
    let share = column / DOTTED_MAP_WIDTH;
    DOTTED_MAP_BOUNDS.lng_min + share * span
}

fn latitude_of(line: f64) -> f64 {
    let span = DOTTED_MAP_BOUNDS.lat_max - DOTTED_MAP_BOUNDS.lat_min;
    let share = line / DOTTED_MAP_HEIGHT;
    DOTTED_MAP_BOUNDS.lat_max - share * span
}

fn land_of() -> Vec<Vector> {
    let mut land = Vec::new();
    for run in DOTTED_MAP_PATH.split('M').filter_map(map_run_of) {
        let latitude = latitude_of(run.line);
        for step in 0..=run.length {
            let longitude = longitude_of(run.column + step as f64);
            land.push(vector_of(latitude, longitude));
        }
    }
    land
}

struct GlobeWord {
    text: &'static str,
    place: Vector,
    language: Option<usize>,
}

fn words_of() -> Vec<GlobeWord> {
    let spoken = LANGUAGES
        .iter()
        .enumerate()
        .map(|(index, language)| GlobeWord {
            text: language.greeting,
            place: vector_of(language.centre[0], language.centre[1]),
            language: Some(index),
        });
    let written = PLACES.iter().map(|place| GlobeWord {
        text: place.greeting,
        place: vector_of(place.location[0], place.location[1]),
        language: None,
    });
    spoken.chain(written).collect()
}

#[derive(Clone, Copy, Default)]
struct WordBox {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl WordBox {
    fn holds(&self, x: f64, y: f64) -> bool {
        let is_across = (self.left..=self.right).contains(&x);
        let is_down = (self.top..=self.bottom).contains(&y);
        is_across && is_down
    }

    fn overlaps(&self, other: &Self) -> bool {
        let is_left_of = self.right + WORD_GAP_PX <= other.left;
        let is_right_of = other.right + WORD_GAP_PX <= self.left;
        let is_above = self.bottom + WORD_GAP_PX <= other.top;
        let is_below = other.bottom + WORD_GAP_PX <= self.top;
        let is_apart_across = is_left_of || is_right_of;
        let is_apart_down = is_above || is_below;
        !is_apart_across && !is_apart_down
    }
}

/// Where a word stands on this frame.
struct WordFrame {
    x: f64,
    y: f64,
    facing: f64,
    emphasis: f64,
    size: f64,
    area: WordBox,
    text: &'static str,
    is_placed: bool,
}

struct Facing {
    sin_longitude: f64,
    cos_longitude: f64,
    sin_latitude: f64,
    cos_latitude: f64,
}

/// A direction seen from the front: across, up, then towards the eye.
struct Seen {
    across: f64,
    up: f64,
    depth: f64,
}

impl Facing {
    fn see(&self, vector: &Vector) -> Seen {
        let turned_front = vector.east * self.sin_longitude + vector.front * self.cos_longitude;
        let across = vector.east * self.cos_longitude - vector.front * self.sin_longitude;
        let up = vector.north * self.cos_latitude - turned_front * self.sin_latitude;
        let depth = vector.north * self.sin_latitude + turned_front * self.cos_latitude;
        Seen { across, up, depth }
    }
}

/// The disc of the globe, in pixels from the corner of its box.
#[derive(Clone, Copy)]
struct Disc {
    corner: Point<Pixels>,
    x: f64,
    y: f64,
    radius: f64,
}

impl Disc {
    fn new(bounds: Bounds<Pixels>) -> Self {
        let width = f64::from(bounds.size.width);
        let height = f64::from(bounds.size.height);
        let radius = width.min(height) / 2.0 - RIM_PX;
        Self {
            corner: bounds.origin,
            x: width / 2.0,
            y: height / 2.0,
            radius: radius.max(0.0),
        }
    }

    fn place(&self, x: f64, y: f64) -> Point<Pixels> {
        point(self.corner.x + px(x as f32), self.corner.y + px(y as f32))
    }

    fn has_corner(&self, x: f64, y: f64) -> bool {
        let across = x - self.x;
        let down = y - self.y;
        across.hypot(down) <= self.radius - 1.0
    }

    fn has_box(&self, area: &WordBox) -> bool {
        let corners = [
            (area.left, area.top),
            (area.right, area.top),
            (area.left, area.bottom),
            (area.right, area.bottom),
        ];
        corners.into_iter().all(|(x, y)| self.has_corner(x, y))
    }
}

fn share_of_step(step: usize) -> f64 {
    (step as f64 + 0.5) / DOT_STEPS as f64
}

fn step_of_depth(depth: f64) -> usize {
    let step = (depth * DOT_STEPS as f64) as usize;
    step.min(DOT_STEPS - 1)
}

fn ramp_of(from: f64, to: f64, value: f64) -> f64 {
    let progress = (value - from) / (to - from);
    let bounded = progress.clamp(0.0, 1.0);
    let easing = 3.0 - 2.0 * bounded;
    bounded * bounded * easing
}

fn moved_towards(current: f64, target: f64, step: f64) -> f64 {
    if current < target {
        return target.min(current + step);
    }
    target.max(current - step)
}

fn eased_of(progress: f64) -> f64 {
    if progress < 0.5 {
        return 4.0 * progress.powi(3);
    }
    let left = 2.0 - 2.0 * progress;
    1.0 - left.powi(3) / 2.0
}

fn bounded_latitude_of(latitude: f64) -> f64 {
    latitude.clamp(-MAX_LATITUDE, MAX_LATITUDE)
}

#[derive(Clone, Copy)]
struct Turn {
    from_longitude: f64,
    from_latitude: f64,
    to_longitude: f64,
    to_latitude: f64,
    started_at: f64,
}

#[derive(Clone, Copy)]
struct Grab {
    x: f64,
    y: f64,
    moved_at: f64,
}

/// The order in which words take their room: the picked one, those on screen, then new ones.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pass {
    Picked,
    Shown,
    New,
}

const PASSES: [Pass; 3] = [Pass::Picked, Pass::Shown, Pass::New];

struct WordGlobe {
    land: Vec<Vector>,
    words: Vec<GlobeWord>,
    /// How visible each word is, from 0 to 1.
    shown: Vec<f64>,
    are_words_settled: bool,
    longitude: f64,
    latitude: f64,
    turn: Option<Turn>,
    lit: usize,
    fading: Option<usize>,
    glow: f64,
    spin_longitude: f64,
    spin_latitude: f64,
    grab: Option<Grab>,
    is_live: bool,
    last_tick: Option<f64>,
    radius: f64,
}

impl WordGlobe {
    fn new(start: usize) -> Self {
        let centre = LANGUAGES[start].centre;
        let words = words_of();
        Self {
            land: land_of(),
            shown: vec![0.0; words.len()],
            words,
            are_words_settled: true,
            longitude: centre[1],
            latitude: bounded_latitude_of(centre[0]),
            turn: None,
            lit: start,
            fading: None,
            glow: 1.0,
            spin_longitude: 0.0,
            spin_latitude: 0.0,
            grab: None,
            is_live: false,
            last_tick: None,
            radius: 1.0,
        }
    }

    fn facing(&self) -> Facing {
        let longitude = radians_of(self.longitude);
        let latitude = radians_of(self.latitude);
        Facing {
            sin_longitude: longitude.sin(),
            cos_longitude: longitude.cos(),
            sin_latitude: latitude.sin(),
            cos_latitude: latitude.cos(),
        }
    }

    fn light_of(&self, language: Option<usize>) -> f64 {
        if language.is_none() {
            return 0.0;
        }
        if language == Some(self.lit) {
            return self.glow;
        }
        if language == self.fading {
            return 1.0 - self.glow;
        }
        0.0
    }

    fn stop_spin(&mut self) {
        self.spin_longitude = 0.0;
        self.spin_latitude = 0.0;
    }

    fn end_light(&mut self) {
        self.glow = 1.0;
        self.fading = None;
    }

    fn arrive(&mut self, turn: Turn) {
        self.longitude = turn.to_longitude;
        self.latitude = turn.to_latitude;
        self.turn = None;
        self.end_light();
    }

    fn set_live(&mut self, is_live: bool) {
        self.is_live = is_live;
        if is_live {
            return;
        }
        self.last_tick = None;
        self.stop_spin();
        if let Some(turn) = self.turn {
            self.arrive(turn);
        }
    }

    fn turn_to(&mut self, index: usize, now: f64) {
        let centre = LANGUAGES[index].centre;
        let to_longitude = nearest_angle_of(centre[1], self.longitude);
        let to_latitude = bounded_latitude_of(centre[0]);
        let longitude_gap = (to_longitude - self.longitude).abs();
        let latitude_gap = (to_latitude - self.latitude).abs();
        let is_there = longitude_gap + latitude_gap < ALREADY_THERE;
        let is_same_language = index == self.lit;
        if is_same_language && is_there {
            return;
        }
        if !is_same_language {
            self.fading = Some(self.lit);
            self.lit = index;
            self.glow = 0.0;
        }
        self.stop_spin();
        let turn = Turn {
            from_longitude: self.longitude,
            from_latitude: self.latitude,
            to_longitude,
            to_latitude,
            started_at: now,
        };
        if self.is_live {
            self.turn = Some(turn);
            return;
        }
        self.arrive(turn);
    }

    fn take(&mut self, x: f64, y: f64, now: f64) {
        self.stop_spin();
        self.end_light();
        self.turn = None;
        self.grab = Some(Grab {
            x,
            y,
            moved_at: now,
        });
    }

    fn drag(&mut self, x: f64, y: f64, now: f64) -> bool {
        let Some(grab) = self.grab else {
            return false;
        };
        let degrees_per_pixel = degrees_of(1.0 / self.radius.max(1.0));
        let elapsed = (now - grab.moved_at).max(1.0);
        let turned = (grab.x - x) * degrees_per_pixel;
        let tilted = (y - grab.y) * degrees_per_pixel;
        let spin_longitude = (turned / elapsed).clamp(-MAX_SPIN, MAX_SPIN);
        let spin_latitude = (tilted / elapsed).clamp(-MAX_SPIN, MAX_SPIN);
        self.longitude += turned;
        self.latitude = bounded_latitude_of(self.latitude + tilted);
        self.spin_longitude = (self.spin_longitude + spin_longitude) / 2.0;
        self.spin_latitude = (self.spin_latitude + spin_latitude) / 2.0;
        self.grab = Some(Grab {
            x,
            y,
            moved_at: now,
        });
        true
    }

    fn let_go(&mut self, now: f64) -> bool {
        let Some(grab) = self.grab.take() else {
            return false;
        };
        let was_held_still = now - grab.moved_at > HELD_STILL_MS;
        if was_held_still || !self.is_live {
            self.stop_spin();
        }
        true
    }

    fn step_turn(&mut self, turn: Turn, now: f64) {
        let progress = (now - turn.started_at) / TURN_MS;
        if progress >= 1.0 {
            self.arrive(turn);
            return;
        }
        let eased = eased_of(progress.max(0.0));
        let longitude_gap = turn.to_longitude - turn.from_longitude;
        let latitude_gap = turn.to_latitude - turn.from_latitude;
        self.longitude = turn.from_longitude + longitude_gap * eased;
        self.latitude = turn.from_latitude + latitude_gap * eased;
        self.glow = eased;
    }

    fn step_spin(&mut self, elapsed: f64) {
        let decay = (-elapsed / MOMENTUM_DECAY_MS).exp();
        let latitude = self.latitude + self.spin_latitude * elapsed;
        self.longitude += self.spin_longitude * elapsed;
        self.latitude = bounded_latitude_of(latitude);
        self.spin_longitude *= decay;
        self.spin_latitude *= decay;
    }

    fn is_at_rest(&self) -> bool {
        let speed = self.spin_longitude.hypot(self.spin_latitude);
        let is_coasting = self.grab.is_none() && speed > MIN_SPIN;
        let is_moving = self.turn.is_some() || is_coasting;
        !is_moving && self.are_words_settled
    }

    /// Moves on to `now`, and gives the time since the last frame.
    fn tick(&mut self, now: f64) -> f64 {
        let last_tick = self.last_tick.unwrap_or(now);
        let elapsed = (now - last_tick).min(MAX_STEP_MS);
        self.last_tick = Some(now);
        if self.grab.is_some() {
            return elapsed;
        }
        match self.turn {
            Some(turn) => self.step_turn(turn, now),
            None => self.step_spin(elapsed),
        }
        elapsed
    }

    fn frame_word(
        &self,
        word: &GlobeWord,
        facing: &Facing,
        disc: &Disc,
        window: &Window,
    ) -> WordFrame {
        let seen = facing.see(&word.place);
        let emphasis = self.light_of(word.language);
        let size = WORD_PX + (PICKED_WORD_PX - WORD_PX) * emphasis;
        let x = disc.x + seen.across * disc.radius;
        let y = disc.y - seen.up * disc.radius;
        let turned_to_us = ramp_of(WORD_FADE_FROM, WORD_FADE_TO, seen.depth);
        let mut frame = WordFrame {
            x,
            y,
            facing: turned_to_us,
            emphasis,
            size,
            area: WordBox::default(),
            text: word.text,
            is_placed: false,
        };
        if turned_to_us <= 0.0 {
            return frame;
        }
        let line = shaped(word.text, size, transparent_black(), window);
        let reach_across = f64::from(line.width) / 2.0 + WORD_PAD_PX;
        let ink_height = (INK_ASCENT + INK_DESCENT) * size;
        let reach_down = ink_height / 2.0 + WORD_PAD_PX;
        frame.area = WordBox {
            left: x - reach_across,
            top: y - reach_down,
            right: x + reach_across,
            bottom: y + reach_down,
        };
        frame
    }

    fn pass_of(&self, index: usize) -> Pass {
        let is_picked = self.words[index].language == Some(self.lit);
        if is_picked {
            return Pass::Picked;
        }
        if self.shown[index] > 0.5 {
            return Pass::Shown;
        }
        Pass::New
    }

    fn collides(&self, frames: &[WordFrame], index: usize, is_newcomer: bool) -> bool {
        let area = &frames[index].area;
        frames.iter().enumerate().any(|(other_index, other)| {
            if other_index == index {
                return false;
            }
            let is_visible = self.shown[other_index] > MIN_ALPHA;
            let is_leaving = is_newcomer && is_visible;
            let is_in_the_way = other.is_placed || is_leaving;
            is_in_the_way && other.area.overlaps(area)
        })
    }

    fn fits(&self, frames: &[WordFrame], index: usize, disc: &Disc) -> bool {
        let frame = &frames[index];
        let is_facing = frame.facing > 0.0;
        if !is_facing || !disc.has_box(&frame.area) {
            return false;
        }
        let is_newcomer = self.pass_of(index) == Pass::New;
        !self.collides(frames, index, is_newcomer)
    }

    fn place_words(&self, frames: &mut [WordFrame], disc: &Disc) {
        let mut placed_count = 0;
        for pass in PASSES {
            for index in 0..frames.len() {
                let is_its_pass = self.pass_of(index) == pass;
                let has_room = placed_count < MAX_WORDS;
                if !is_its_pass || !has_room {
                    continue;
                }
                if self.fits(frames, index, disc) {
                    frames[index].is_placed = true;
                    placed_count += 1;
                }
            }
        }
    }

    fn fade_words(&mut self, frames: &[WordFrame], elapsed: f64) {
        let step = elapsed / WORD_FADE_MS;
        let mut is_settled = true;
        for (shown, frame) in self.shown.iter_mut().zip(frames) {
            let mut target = 0.0;
            if frame.is_placed {
                target = 1.0;
            }
            if self.is_live {
                *shown = moved_towards(*shown, target, step);
            } else {
                *shown = target;
            }
            if *shown != target {
                is_settled = false;
            }
        }
        self.are_words_settled = is_settled;
    }

    fn paint_dots(&self, frames: &[WordFrame], facing: &Facing, disc: &Disc, window: &mut Window) {
        let covers: Vec<(WordBox, f64)> = frames
            .iter()
            .zip(&self.shown)
            .map(|(frame, shown)| (frame.area, shown * frame.facing))
            .filter(|(_, alpha)| *alpha >= MIN_ALPHA)
            .collect();
        let ink = theme().foreground;
        for vector in &self.land {
            let seen = facing.see(vector);
            if seen.depth <= 0.0 {
                continue;
            }
            let share = share_of_step(step_of_depth(seen.depth));
            let radius = DOT_RIM_PX + (DOT_FRONT_PX - DOT_RIM_PX) * share;
            let alpha = DOT_RIM_ALPHA + (DOT_FRONT_ALPHA - DOT_RIM_ALPHA) * share;
            let x = disc.x + seen.across * disc.radius;
            let y = disc.y - seen.up * disc.radius;
            let cover = covers.iter().find(|(area, _)| area.holds(x, y));
            let hidden = cover.map_or(0.0, |(_, alpha)| *alpha);
            let color = ink.opacity((alpha * (1.0 - hidden)) as f32);
            paint_disc(disc.place(x, y), radius, color, window);
        }
    }

    /// Draws the globe, and says whether it has further to go.
    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> bool {
        let disc = Disc::new(bounds);
        self.radius = disc.radius;
        if disc.radius <= 0.0 {
            return false;
        }
        let elapsed = self.tick(now_ms());
        let facing = self.facing();
        let mut frames: Vec<WordFrame> = self
            .words
            .iter()
            .map(|word| self.frame_word(word, &facing, &disc, window))
            .collect();
        self.place_words(&mut frames, &disc);
        self.fade_words(&frames, elapsed);
        let body = theme().foreground.opacity(BODY_ALPHA);
        paint_disc(disc.place(disc.x, disc.y), disc.radius, body, window);
        window.paint_layer(|window| {
            self.paint_dots(&frames, &facing, &disc, window);
        });
        for (frame, shown) in frames.iter().zip(&self.shown) {
            paint_word(frame, *shown, &disc, window, cx);
        }
        let goes_on = !self.is_at_rest();
        if !goes_on {
            self.last_tick = None;
        }
        self.is_live && goes_on
    }
}

fn paint_disc(center: Point<Pixels>, radius: f64, color: Hsla, window: &mut Window) {
    let radius = px(radius as f32);
    let side = radius * 2.0;
    let area = Bounds::centered_at(center, size(side, side));
    window.paint_quad(fill(area, color).corner_radii(radius));
}

fn shaped(text: &'static str, size: f64, color: Hsla, window: &Window) -> ShapedLine {
    let mut style = window.text_style();
    style.font_weight = FontWeight::MEDIUM;
    let mut run = style.to_run(text.len());
    run.color = color;
    let text = SharedString::from(text);
    window
        .text_system()
        .shape_line(text, px(size as f32), &[run], None)
}

/// A word is quiet, or lit when its language is picked.
fn paint_word(frame: &WordFrame, shown: f64, disc: &Disc, window: &mut Window, cx: &mut App) {
    let is_hidden = shown * frame.facing < MIN_ALPHA;
    if is_hidden {
        return;
    }
    let tone = mix(
        theme().primary_ink,
        theme().muted_foreground,
        frame.emphasis as f32,
    );
    let color = tone.opacity((shown * frame.facing) as f32);
    let line = shaped(frame.text, frame.size, color, window);
    let lift = (INK_ASCENT - INK_DESCENT) * frame.size / 2.0;
    let baseline = frame.y + lift;
    let ascent = f64::from(line.ascent);
    let left = frame.x - f64::from(line.width) / 2.0;
    let origin = disc.place(left, baseline - ascent);
    let height = line.ascent + line.descent;
    let _ = line.paint(origin, height, TextAlign::Left, None, window, cx);
}

fn follow_pointer(globe: CopyValue<WordGlobe>, hitbox: Hitbox, window: &mut Window) {
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, _| {
        let is_left = event.button == MouseButton::Left;
        let is_here = phase.bubble() && hitbox.is_hovered(window);
        if !is_left || !is_here {
            return;
        }
        let x = f64::from(event.position.x);
        let y = f64::from(event.position.y);
        globe.with_mut(|globe| globe.take(x, y, now_ms()));
        window.refresh();
    });
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _| {
        if !phase.bubble() {
            return;
        }
        let x = f64::from(event.position.x);
        let y = f64::from(event.position.y);
        let has_moved = globe.with_mut(|globe| globe.drag(x, y, now_ms()));
        if has_moved {
            window.refresh();
        }
    });
    window.on_mouse_event(move |_: &MouseUpEvent, phase, window, _| {
        if !phase.bubble() {
            return;
        }
        let has_let_go = globe.with_mut(|globe| globe.let_go(now_ms()));
        if has_let_go {
            window.refresh();
        }
    });
}

fn language_of(index: usize) -> &'static HelloLanguage {
    &LANGUAGES[index]
}

fn index_of(tag: &str) -> usize {
    let found = LANGUAGES.iter().position(|language| language.tag == tag);
    found.unwrap_or(0)
}

struct GlobeView {
    key: Key,
    index: usize,
    is_playing: bool,
}

component!(GlobeView);

impl GlobeView {
    #[track_caller]
    fn new(index: usize, is_playing: bool) -> Self {
        Self {
            key: Key::here(),
            index,
            is_playing,
        }
    }
}

impl RenderOnce for GlobeView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            index, is_playing, ..
        } = self;
        let globe = use_hook(window, cx, || CopyValue::new(WordGlobe::new(index)));
        let told = use_hook(window, cx, || CopyValue::new((false, index)));
        let (was_playing, last_index) = told.get();
        told.set((is_playing, index));
        globe.with_mut(|globe| {
            if was_playing != is_playing {
                globe.set_live(is_playing);
            }
            if last_index != index {
                globe.turn_to(index, now_ms());
            }
        });
        let drawing = canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |bounds, hitbox, window, cx| {
                follow_pointer(globe, hitbox, window);
                let goes_on = globe.with_mut(|globe| globe.paint(bounds, window, cx));
                if goes_on {
                    window.request_animation_frame();
                }
            },
        );
        div()
            .id("globe")
            .look(
                Look::new()
                    .absolute()
                    .inset_0()
                    .size_full()
                    .cursor_grab()
                    .active(|look| look.cursor_grabbing()),
            )
            .child(drawing.size_full())
    }
}

struct Greeting {
    key: Key,
    language: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(Greeting);

impl Greeting {
    #[track_caller]
    fn new(language: usize, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            language,
            presence,
            motion,
        }
    }
}

impl RenderOnce for Greeting {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let presence = use_row_presence(window, cx, self.presence, self.motion);
        let shown = language_of(self.language);
        let greeting = Look::new()
            .text_left()
            .text_size(rems(2.25))
            .line_height(relative(1.4))
            .font_weight(FontWeight::SEMIBOLD);
        div()
            .look(cn([greeting, presence.look()]))
            .child(shown.greeting)
            .carried(presence)
    }
}

struct HelloGlobe {
    key: Key,
    tag: String,
    on_tag_change: Callback<String>,
}

component!(HelloGlobe);

impl HelloGlobe {
    #[track_caller]
    pub fn new(tag: String) -> Self {
        Self {
            key: Key::here(),
            tag,
            on_tag_change: Callback::new(|_| {}),
        }
    }

    pub fn on_tag_change(mut self, on_tag_change: impl Fn(String) + 'static) -> Self {
        self.on_tag_change = Callback::new(on_tag_change);
        self
    }
}

fn language_item(item: &'static HelloLanguage) -> ToggleGroupItem {
    ToggleGroupItem::new()
        .key(item.tag)
        .value(item.tag)
        .look(
            Look::new()
                .min_w_0()
                .justify_start()
                .gap_1p5()
                .px_2()
                .text_xs()
                .line_height(rems(1.0)),
        )
        .child(div().child(item.endonym))
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .truncate()
                        .font_weight(FontWeight::NORMAL),
                )
                .child(item.name),
        )
}

impl RenderOnce for HelloGlobe {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            tag, on_tag_change, ..
        } = self;

        let play = use_scene_play(window, cx);
        let index = index_of(&tag);
        let greeting_list =
            use_presence_list(window, cx, &[index], |row: &usize| *row, PresenceMode::Wait);
        let greeting_rows = greeting_list.rows();
        let presence_motion = rise_presence_of(play.is_still);
        let language = language_of(index);
        let pressed = vec![language.tag.to_string()];
        let pick = move |pressed: Vec<String>| {
            let Some(next) = pressed.into_iter().next() else {
                return;
            };
            on_tag_change.call(next);
        };
        let globe = div()
            .look(
                Look::new()
                    .relative()
                    .aspect_square()
                    .w_full()
                    .max_w_72()
                    .flex_shrink_0()
                    .at_container(px(512.0), |look| look.w(rems(15.0))),
            )
            .child(GlobeView::new(index, play.is_playing));
        let greeting = div()
            .look(
                Look::new()
                    .flex()
                    .min_h(rems(4.75))
                    .flex_col()
                    .justify_end()
                    .gap_1(),
            )
            .children(
                greeting_rows
                    .into_iter()
                    .map(|row| Greeting::new(row.item, row.presence, presence_motion).key(row.key)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(format!("{}, {} script", language.name, language.script)),
            );
        let languages = ToggleGroup::new()
            .look(Look::new().grid().w_full().grid_cols(2).gap_0p5())
            .aria_label("Language")
            .value(pressed)
            .on_value_change(pick)
            .travel(true)
            .size(ToggleSize::Sm)
            .children(LANGUAGES.iter().map(language_item));
        div()
            .look(
                Look::new()
                    .container()
                    .relative()
                    .w_full()
                    .max_w(rems(36.0)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_4()
                            .at_container(px(512.0), |look| look.flex_row().gap_6()),
                    )
                    .child(globe)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .w_full()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .gap_3(),
                            )
                            .child(greeting)
                            .child(languages),
                    ),
            )
            .child(play.probe())
    }
}

static LANGUAGES: [HelloLanguage; 10] = [
    HelloLanguage {
        tag: "en",
        name: "English",
        endonym: "English",
        script: "Latin",
        greeting: "Hello",
        centre: [39.0, -98.0],
    },
    HelloLanguage {
        tag: "ru",
        name: "Russian",
        endonym: "Русский",
        script: "Cyrillic",
        greeting: "Привет",
        centre: [58.0, 70.0],
    },
    HelloLanguage {
        tag: "ar",
        name: "Arabic",
        endonym: "العربية",
        script: "Arabic",
        greeting: "مرحبا",
        centre: [26.0, 38.0],
    },
    HelloLanguage {
        tag: "hi",
        name: "Hindi",
        endonym: "हिन्दी",
        script: "Devanagari",
        greeting: "नमस्ते",
        centre: [22.0, 79.0],
    },
    HelloLanguage {
        tag: "zh",
        name: "Chinese",
        endonym: "中文",
        script: "Han",
        greeting: "你好",
        centre: [34.0, 105.0],
    },
    HelloLanguage {
        tag: "ja",
        name: "Japanese",
        endonym: "日本語",
        script: "Kana",
        greeting: "こんにちは",
        centre: [37.0, 138.0],
    },
    HelloLanguage {
        tag: "ko",
        name: "Korean",
        endonym: "한국어",
        script: "Hangul",
        greeting: "안녕하세요",
        centre: [37.0, 127.5],
    },
    HelloLanguage {
        tag: "el",
        name: "Greek",
        endonym: "Ελληνικά",
        script: "Greek",
        greeting: "Γεια σου",
        centre: [38.5, 23.5],
    },
    HelloLanguage {
        tag: "he",
        name: "Hebrew",
        endonym: "עברית",
        script: "Hebrew",
        greeting: "שלום",
        centre: [31.5, 35.0],
    },
    HelloLanguage {
        tag: "th",
        name: "Thai",
        endonym: "ไทย",
        script: "Thai",
        greeting: "สวัสดี",
        centre: [15.0, 101.0],
    },
];

static PLACES: [HelloPlace; 23] = [
    HelloPlace {
        greeting: "Hola",
        location: [23.6, -102.5],
    },
    HelloPlace {
        greeting: "Bonjour",
        location: [50.0, -72.0],
    },
    HelloPlace {
        greeting: "Hola",
        location: [4.5, -74.0],
    },
    HelloPlace {
        greeting: "Hola",
        location: [-34.0, -64.0],
    },
    HelloPlace {
        greeting: "Olá",
        location: [-10.0, -52.0],
    },
    HelloPlace {
        greeting: "Aloha",
        location: [20.8, -156.3],
    },
    HelloPlace {
        greeting: "Hola",
        location: [40.0, -3.7],
    },
    HelloPlace {
        greeting: "Bonjour",
        location: [46.6, 2.4],
    },
    HelloPlace {
        greeting: "Hallo",
        location: [51.2, 10.4],
    },
    HelloPlace {
        greeting: "Hej",
        location: [62.0, 15.0],
    },
    HelloPlace {
        greeting: "Привіт",
        location: [49.0, 31.5],
    },
    HelloPlace {
        greeting: "Merhaba",
        location: [39.0, 35.0],
    },
    HelloPlace {
        greeting: "مرحبا",
        location: [31.8, -7.0],
    },
    HelloPlace {
        greeting: "Sannu",
        location: [12.0, 8.5],
    },
    HelloPlace {
        greeting: "Habari",
        location: [-3.4, 36.0],
    },
    HelloPlace {
        greeting: "Sawubona",
        location: [-28.5, 30.5],
    },
    HelloPlace {
        greeting: "سلام",
        location: [32.5, 54.0],
    },
    HelloPlace {
        greeting: "Привет",
        location: [62.0, 125.0],
    },
    HelloPlace {
        greeting: "Xin chào",
        location: [16.0, 107.8],
    },
    HelloPlace {
        greeting: "Kumusta",
        location: [12.9, 122.0],
    },
    HelloPlace {
        greeting: "Halo",
        location: [-2.5, 118.0],
    },
    HelloPlace {
        greeting: "Hello",
        location: [-25.0, 134.0],
    },
    HelloPlace {
        greeting: "Kia ora",
        location: [-41.0, 174.0],
    },
];

const START_TAG: &str = "en";

const TOUR: [&str; 5] = ["ja", "ar", "hi", "ru", "el"];

const TOUR_HOLD_MS: f64 = 3200.0;

fn announcement_of(tag: &str) -> String {
    let found = LANGUAGES.iter().find(|item| item.tag == tag);
    let Some(language) = found else {
        return String::new();
    };
    format!("{}: {}", language.name, language.greeting)
}

fn tour_step_of(tag: Signal<String>, stop: &'static str) -> AutoplayStep {
    AutoplayStep::new(TOUR_HOLD_MS, move || tag.set(stop.to_string()))
}

pub struct Illustration12 {
    key: Key,
}

component!(Illustration12);
ndekoui_gpui::default_new!(Illustration12);

#[allow(dead_code)]
impl Illustration12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Illustration12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tag = use_signal(window, cx, || START_TAG.to_string());
        let steps: Vec<AutoplayStep> = TOUR
            .into_iter()
            .map(|stop| tour_step_of(tag, stop))
            .collect();
        let options = AutoplayOptions::new()
            .loop_after(TOUR_HOLD_MS)
            .on_reset(move || tag.set(START_TAG.to_string()));
        let autoplay = use_autoplay(window, cx, steps, options);
        let current = tag();
        let announcement = announcement_of(&current);
        let message = spoken_unless(autoplay.is_autoplaying(), &announcement).to_string();
        div()
            .look(Look::new().relative().flex().w_full().justify_center())
            .child(HelloGlobe::new(current).on_tag_change(move |next: String| tag.set(next)))
            .child(LiveRegion::new().message(message))
            .child(autoplay.probe())
    }
}

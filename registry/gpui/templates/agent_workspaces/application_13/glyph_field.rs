use gpui::{
    Bounds, FontId, GlyphId, MouseDownEvent, Pixels, Point, SharedString, Size, TextRun, canvas,
    font, point,
};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::{Pace, Pen, Scene, Stage};
use ndekoui_gpui::time::now_ms;

use super::session;

const CELL_PX: f64 = 22.0;

const GLYPH_PX: Pixels = px(12.0);

const GLYPHS: [&str; 3] = ["·", "+", "/"];

const DOT_SHARE: u32 = 62;

const DOT_OR_PLUS_SHARE: u32 = 86;

const LENS_RADIUS_PX: f64 = 150.0;

const LENS_INK: f64 = 0.6;

const RIPPLE_MS: f64 = 1500.0;

const RIPPLE_SPEED_PX: f64 = 560.0;

const RIPPLE_HALF_BAND_PX: f64 = 27.0;

const RIPPLE_PUSH_PX: f64 = 5.0;

const RIPPLE_INK: f64 = 0.55;

const POINTER_EASE_S: f64 = 0.12;

const DEMO_EASE_S: f64 = 0.38;

const FADE_EASE_S: f64 = 0.25;

const REST_PX: f64 = 0.4;

const REST_ALPHA: f64 = 0.01;

const SOLID: &str = "[data-solid]";

/// Which glyph a cell shows. It never changes.
fn glyph_index_of(column: i64, row: i64) -> usize {
    let column_hash = (column as u32).wrapping_mul(73_856_093);
    let row_hash = (row as u32).wrapping_mul(19_349_663);
    let mixed = (column_hash ^ row_hash).wrapping_mul(2_654_435_761);
    let share = mixed % 100;
    if share < DOT_SHARE {
        return 0;
    }
    if share < DOT_OR_PLUS_SHARE {
        return 1;
    }
    2
}

/// The cells of a row or of a column that a circle can reach.
fn cells_around(centre: f64, reach: f64, extent: f64) -> std::ops::RangeInclusive<i64> {
    let cell_at = |position: f64| (position / CELL_PX).floor() as i64;
    let first = cell_at(centre - reach).max(0);
    let last = cell_at(centre + reach).min(cell_at(extent));
    first..=last
}

fn centre_of(cell: i64) -> f64 {
    (cell as f64 + 0.5) * CELL_PX
}

fn share_of(seconds: f64, ease_seconds: f64) -> f64 {
    let decay = (-seconds / ease_seconds).exp();
    1.0 - decay
}

fn towards(from: f64, to: f64, share: f64) -> f64 {
    from + (to - from) * share
}

#[derive(Clone, Copy, Default)]
struct Lens {
    x: f64,
    y: f64,
    alpha: f64,
}

#[derive(Clone, Copy)]
struct Ripple {
    x: f64,
    y: f64,
    started_at: f64,
}

/// A glyph, with where it is drawn from the middle of its cell.
#[derive(Clone, Copy)]
struct InkedGlyph {
    font_id: FontId,
    id: GlyphId,
    left: Pixels,
    baseline: Pixels,
}

fn inked_glyphs(window: &Window) -> Vec<InkedGlyph> {
    let mut inked = Vec::new();
    for glyph in GLYPHS {
        let run = TextRun {
            len: glyph.len(),
            font: font(MONO),
            color: black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let text = SharedString::from(glyph);
        let line = window
            .text_system()
            .shape_line(text, GLYPH_PX, &[run], None);
        let shaped = line.runs.first();
        let Some((shaped, first)) = shaped.and_then(|run| Some((run, run.glyphs.first()?))) else {
            continue;
        };
        inked.push(InkedGlyph {
            font_id: shaped.font_id,
            id: first.id,
            left: -line.width / 2.0,
            baseline: (line.ascent - line.descent) / 2.0,
        });
    }
    inked
}

/// Quiet marks that show around the pointer, and in the rings a press sends out.
#[derive(Default)]
struct GlyphScene {
    room: Size<f64>,
    is_active: bool,
    is_still: bool,
    lens: Lens,
    target: Lens,
    ease_s: f64,
    demo: Option<session::Point>,
    has_pointer: bool,
    ripples: Vec<Ripple>,
    glyphs: Vec<InkedGlyph>,
}

impl GlyphScene {
    fn is_live(&self) -> bool {
        self.is_active && !self.is_still
    }

    fn settle(&mut self) {
        self.lens = self.target;
        self.ripples.clear();
    }

    fn aim_at(&mut self, x: f64, y: f64, ease_s: f64) {
        let was_away = self.lens.alpha <= REST_ALPHA;
        self.target = Lens { x, y, alpha: 1.0 };
        self.ease_s = ease_s;
        if was_away {
            self.lens.x = x;
            self.lens.y = y;
        }
    }

    fn aim_at_demo(&mut self) {
        let Some(demo) = self.demo else {
            self.target.alpha = 0.0;
            return;
        };
        let x = demo.x * self.room.width;
        let y = demo.y * self.room.height;
        self.aim_at(x, y, DEMO_EASE_S);
    }

    fn set_demo(&mut self, demo: Option<session::Point>) {
        if self.demo == demo {
            return;
        }
        self.demo = demo;
        if !self.has_pointer {
            self.aim_at_demo();
        }
    }

    fn start_ripple(&mut self, x: f64, y: f64) {
        if !self.is_live() {
            return;
        }
        self.ripples.push(Ripple {
            x,
            y,
            started_at: now_ms(),
        });
    }

    fn ripple_demo(&mut self) {
        self.start_ripple(self.target.x, self.target.y);
    }

    fn is_at_rest(&self) -> bool {
        let across = self.target.x - self.lens.x;
        let down = self.target.y - self.lens.y;
        let alpha_gap = (self.target.alpha - self.lens.alpha).abs();
        let is_there = across.hypot(down) < REST_PX;
        let is_faded = alpha_gap < REST_ALPHA;
        is_there && is_faded && self.ripples.is_empty()
    }

    fn stamp(&self, pen: &mut Pen<'_>, cell: (i64, i64), at: Point<f64>, ink: f64) {
        let (column, row) = cell;
        let Some(glyph) = self.glyphs.get(glyph_index_of(column, row)) else {
            return;
        };
        let middle = pen.at(at.x, at.y);
        let origin = middle + point(glyph.left, glyph.baseline);
        let color = theme().muted_foreground.opacity(ink as f32);
        let _ = pen
            .window
            .paint_glyph(origin, glyph.font_id, glyph.id, GLYPH_PX, color);
    }

    fn paint_lens(&self, pen: &mut Pen<'_>) {
        let lens = self.lens;
        if lens.alpha <= REST_ALPHA {
            return;
        }
        for row in cells_around(lens.y, LENS_RADIUS_PX, self.room.height) {
            for column in cells_around(lens.x, LENS_RADIUS_PX, self.room.width) {
                let at = point(centre_of(column), centre_of(row));
                let distance = (at.x - lens.x).hypot(at.y - lens.y);
                if distance >= LENS_RADIUS_PX {
                    continue;
                }
                let closeness = 1.0 - distance / LENS_RADIUS_PX;
                let softness = closeness * closeness;
                let ink = softness * lens.alpha * LENS_INK;
                self.stamp(pen, (column, row), at, ink);
            }
        }
    }

    fn paint_ripple(&self, pen: &mut Pen<'_>, ripple: Ripple, now: f64) {
        let age = now - ripple.started_at;
        let life = 1.0 - age / RIPPLE_MS;
        if life <= 0.0 {
            return;
        }
        let radius = age / 1000.0 * RIPPLE_SPEED_PX;
        let reach = radius + RIPPLE_HALF_BAND_PX;
        for row in cells_around(ripple.y, reach, self.room.height) {
            for column in cells_around(ripple.x, reach, self.room.width) {
                let centre = point(centre_of(column), centre_of(row));
                let across = centre.x - ripple.x;
                let down = centre.y - ripple.y;
                let distance = across.hypot(down);
                let gap = (distance - radius).abs();
                if gap >= RIPPLE_HALF_BAND_PX {
                    continue;
                }
                let crest = 1.0 - gap / RIPPLE_HALF_BAND_PX;
                let strength = crest * life;
                let push = strength * RIPPLE_PUSH_PX / distance.max(1.0);
                let at = point(centre.x + across * push, centre.y + down * push);
                self.stamp(pen, (column, row), at, strength * RIPPLE_INK);
            }
        }
    }
}

impl Scene for GlyphScene {
    fn fit(&mut self, room: Size<f64>, is_still: bool) {
        self.room = room;
        self.is_still = is_still;
        if !self.has_pointer {
            self.aim_at_demo();
        }
        self.settle();
    }

    fn step(&mut self, seconds: f64, now: f64) -> Pace {
        if !self.is_live() {
            self.settle();
            return Pace::Rest;
        }
        let share = share_of(seconds, self.ease_s);
        let fade = share_of(seconds, FADE_EASE_S);
        self.lens.x = towards(self.lens.x, self.target.x, share);
        self.lens.y = towards(self.lens.y, self.target.y, share);
        self.lens.alpha = towards(self.lens.alpha, self.target.alpha, fade);
        self.ripples
            .retain(|ripple| now - ripple.started_at < RIPPLE_MS);
        if self.is_at_rest() {
            self.settle();
            return Pace::Rest;
        }
        Pace::Smooth
    }

    fn paint(&mut self, pen: &mut Pen<'_>) {
        if self.glyphs.is_empty() {
            self.glyphs = inked_glyphs(pen.window);
        }
        let now = now_ms();
        self.paint_lens(pen);
        for ripple in &self.ripples {
            self.paint_ripple(pen, *ripple, now);
        }
    }

    fn pointer_moved(&mut self, at: Point<f64>) {
        if !self.is_live() {
            return;
        }
        self.has_pointer = true;
        self.aim_at(at.x, at.y, POINTER_EASE_S);
    }

    fn pointer_left(&mut self) {
        self.has_pointer = false;
        if self.is_live() {
            self.aim_at_demo();
        }
    }
}

fn is_on_solid(at: Point<Pixels>) -> bool {
    let solids = page::places_of(SOLID);
    solids.iter().any(|solid| solid.place.contains(&at))
}

/// A press on the empty space sends a ring out. Drawn first, it hears a press last: the controls
/// have taken theirs by then.
fn hear_presses(scene: CopyValue<GlyphScene>, pressed: Signal<u32>) -> impl IntoElement {
    let listen = move |frame: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, _| {
            let is_here = phase.bubble() && frame.contains(&event.position);
            let is_taken = window.default_prevented();
            if !is_here || is_taken || is_on_solid(event.position) {
                return;
            }
            let x = f64::from(event.position.x - frame.left());
            let y = f64::from(event.position.y - frame.top());
            scene.with_mut(|scene| scene.start_ripple(x, y));
            pressed.with_mut(|count| *count = count.wrapping_add(1));
        });
    };
    canvas(|_, _, _| (), listen).absolute().inset_0()
}

pub struct GlyphField {
    key: Key,
    is_active: bool,
    demo_lens: Option<session::Point>,
    demo_ripples: u32,
}

component!(GlyphField);
ndekoui_gpui::default_new!(GlyphField);

#[allow(dead_code)]
impl GlyphField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_active: false,
            demo_lens: None,
            demo_ripples: 0,
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn demo_lens(mut self, demo_lens: session::Point) -> Self {
        self.demo_lens = Some(demo_lens);
        self
    }

    pub fn demo_ripples(mut self, demo_ripples: u32) -> Self {
        self.demo_ripples = demo_ripples;
        self
    }
}

impl RenderOnce for GlyphField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_active,
            demo_lens,
            demo_ripples,
            ..
        } = self;

        let scene = use_hook(window, cx, || CopyValue::new(GlyphScene::default()));
        let seen_ripples = use_hook(window, cx, || CopyValue::new(demo_ripples));
        let pressed = use_signal(window, cx, || 0_u32);
        // Read, so that a press draws the scene again.
        pressed();
        let has_new_ripple = demo_ripples > seen_ripples.get();
        seen_ripples.set(demo_ripples);
        scene.with_mut(|scene| {
            scene.is_active = is_active;
            scene.set_demo(demo_lens);
            if has_new_ripple {
                scene.ripple_demo();
            }
        });
        div()
            .absolute()
            .inset_0()
            .child(Stage::new(scene).is_interactive(true))
            .child(hear_presses(scene, pressed))
    }
}

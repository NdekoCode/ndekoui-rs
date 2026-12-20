use leptos::prelude::{document, window};
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::HtmlCanvasElement;
use leptos::web_sys::js_sys::{Array, Function, Reflect};

use crate::components::illustration::parts::canvas::{Pen, pen_of};

const CELL_PX: f64 = 22.0;

const HALF_CELL_PX: f64 = CELL_PX / 2.0;

const GLYPH_PX: f64 = 12.0;

const SPRITE_PX: f64 = 16.0;

const HALF_SPRITE_PX: f64 = SPRITE_PX / 2.0;

const GLYPHS: [&str; 3] = ["·", "+", "/"];

/// Out of a hundred cells, how many are dots and how many are dots or plus
/// signs. The rest are slashes.
const DOT_SHARE: u32 = 62;

const DOT_OR_PLUS_SHARE: u32 = 86;

const LENS_RADIUS_PX: f64 = 150.0;

/// The glyphs stay faint at the heart of the lens: text sits above the
/// field and must stay easy to read.
const LENS_INK: f64 = 0.6;

pub const RIPPLE_MS: f64 = 1500.0;

const RIPPLE_SPEED_PX: f64 = 560.0;

const RIPPLE_HALF_BAND_PX: f64 = 27.0;

const RIPPLE_PUSH_PX: f64 = 5.0;

const RIPPLE_INK: f64 = 0.55;

/// A backing store above two device pixels a point costs four times the
/// fill for glyphs nobody sees sharper.
const MAX_PIXEL_RATIO: f64 = 2.0;

/// Under this much ink a lens counts as away: it is neither drawn nor
/// waited for.
pub const REST_ALPHA: f64 = 0.01;

/// A sprite is drawn in device pixels, as its side is counted.
const IDENTITY: [f64; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

#[derive(Clone, Copy, Default)]
pub struct Lens {
    pub x: f64,
    pub y: f64,
    pub alpha: f64,
}

#[derive(Clone, Copy)]
pub struct Ripple {
    pub x: f64,
    pub y: f64,
    pub started_at: f64,
}

struct Cells {
    first: i64,
    last: i64,
}

struct Patch {
    x: f64,
    y: f64,
    side: f64,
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

/// The method `name` of `object`, when it has one.
fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

/// The same cell always shows the same glyph, so the field does not
/// shuffle between two frames. The products wrap as `Math.imul` does.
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

/// Each glyph is drawn as text once, in the colour and the mono face of the
/// canvas, then stamped.
fn sprite_of(glyph: &str, ink: &str, face: &str, pixel_ratio: f64) -> Option<HtmlCanvasElement> {
    let created = document().create_element("canvas").ok()?;
    let sprite = created.dyn_into::<HtmlCanvasElement>().ok()?;
    let Some(pen) = pen_of(&sprite, SPRITE_PX, SPRITE_PX) else {
        return Some(sprite);
    };
    pen.call("setTransform", &IDENTITY);
    let side = f64::from(sprite.width());
    let font_size = GLYPH_PX * pixel_ratio;
    let middle = side / 2.0;
    let font = format!("{font_size}px {face}");
    pen.set_text("font", &font);
    pen.set_text("textAlign", "center");
    pen.set_text("textBaseline", "middle");
    pen.set_text("fillStyle", ink);
    let text = JsValue::from_str(glyph);
    let place = JsValue::from_f64(middle);
    let arguments = Array::of3(&text, &place, &place);
    let _ = pen.call_with("fillText", &arguments);
    Some(sprite)
}

fn cell_at(position: f64) -> i64 {
    let ratio = position / CELL_PX;
    ratio.floor() as i64
}

fn cells_around(centre: f64, reach: f64, extent: f64) -> Cells {
    let lowest = cell_at(centre - reach);
    let highest = cell_at(centre + reach);
    let last_cell = cell_at(extent);
    let first = lowest.max(0);
    let last = last_cell.min(highest);
    Cells { first, last }
}

fn centre_of(cell: i64) -> f64 {
    let start = cell as f64 * CELL_PX;
    start + HALF_CELL_PX
}

/// The square a lens or a ring was drawn into, with room for the glyphs
/// that straddle its edge.
fn patch_around(x: f64, y: f64, reach: f64) -> Patch {
    let margin = reach + SPRITE_PX;
    let left = x - margin;
    let top = y - margin;
    let side = margin * 2.0;
    Patch {
        x: left,
        y: top,
        side,
    }
}

/// The canvas of the field: its pen, its size in points, its three glyphs
/// and the squares the last frame drew into.
pub struct Surface {
    canvas: HtmlCanvasElement,
    pen: Pen,
    context: JsValue,
    draw_image: Function,
    clear_rect: Function,
    pub width: f64,
    pub height: f64,
    pixel_ratio: f64,
    sprites: Vec<HtmlCanvasElement>,
    inked: Vec<Patch>,
}

impl Surface {
    /// The field of `canvas`, measured and inked, or `None` when the canvas
    /// gives no 2D context.
    pub fn of(canvas: HtmlCanvasElement) -> Option<Self> {
        let pen = pen_of(&canvas, 0.0, 0.0)?;
        let found = canvas.get_context("2d").ok().flatten()?;
        let context = JsValue::from(found);
        let draw_image = method_of(&context, "drawImage")?;
        let clear_rect = method_of(&context, "clearRect")?;
        let mut surface = Self {
            canvas,
            pen,
            context,
            draw_image,
            clear_rect,
            width: 0.0,
            height: 0.0,
            pixel_ratio: 1.0,
            sprites: Vec::new(),
            inked: Vec::new(),
        };
        // The glyphs are inked before anything can ask for a frame.
        surface.measure();
        Some(surface)
    }

    pub fn canvas(&self) -> &HtmlCanvasElement {
        &self.canvas
    }

    pub fn ink_glyphs(&mut self) {
        let computed = window().get_computed_style(&self.canvas);
        let Some(style) = computed.ok().flatten() else {
            return;
        };
        let ink = style.get_property_value("color").unwrap_or_default();
        let face = style.get_property_value("font-family").unwrap_or_default();
        let ratio = self.pixel_ratio;
        let sprites = GLYPHS
            .iter()
            .map(|glyph| sprite_of(glyph, &ink, &face, ratio));
        let inked: Option<Vec<HtmlCanvasElement>> = sprites.collect();
        self.sprites = inked.unwrap_or_default();
    }

    /// The canvas keeps its pixels when its backing store keeps its size,
    /// so what the last frame drew is wiped first.
    pub fn measure(&mut self) {
        self.wipe();
        let rect = self.canvas.get_bounding_client_rect();
        self.width = rect.width();
        self.height = rect.height();
        self.pixel_ratio = pixel_ratio_of();
        if let Some(pen) = pen_of(&self.canvas, self.width, self.height) {
            self.pen = pen;
        }
        self.ink_glyphs();
    }

    fn stamp(&self, column: i64, row: i64, x: f64, y: f64, ink: f64) {
        let glyph_index = glyph_index_of(column, row);
        let Some(sprite) = self.sprites.get(glyph_index) else {
            return;
        };
        self.pen.set_number("globalAlpha", ink);
        let left = x - HALF_SPRITE_PX;
        let top = y - HALF_SPRITE_PX;
        let arguments = Array::new();
        let image: &JsValue = sprite.as_ref();
        arguments.push(image);
        for value in [left, top, SPRITE_PX, SPRITE_PX] {
            let number = JsValue::from_f64(value);
            arguments.push(&number);
        }
        let _ = self.draw_image.apply(&self.context, &arguments);
    }

    /// Only what the last frame inked is wiped, never the whole canvas: a
    /// still lens leaves most of it untouched.
    fn wipe(&mut self) {
        self.pen.set_number("globalAlpha", 1.0);
        for patch in &self.inked {
            let arguments = Array::new();
            for value in [patch.x, patch.y, patch.side, patch.side] {
                let number = JsValue::from_f64(value);
                arguments.push(&number);
            }
            let _ = self.clear_rect.apply(&self.context, &arguments);
        }
        self.inked.clear();
    }

    /// Only the cells under the lens are drawn: the rest of the field costs
    /// nothing.
    fn paint_lens(&mut self, lens: Lens) {
        if lens.alpha <= REST_ALPHA {
            return;
        }
        let patch = patch_around(lens.x, lens.y, LENS_RADIUS_PX);
        self.inked.push(patch);
        let columns = cells_around(lens.x, LENS_RADIUS_PX, self.width);
        let rows = cells_around(lens.y, LENS_RADIUS_PX, self.height);
        for row in rows.first..=rows.last {
            for column in columns.first..=columns.last {
                let x = centre_of(column);
                let y = centre_of(row);
                let offset_x = x - lens.x;
                let offset_y = y - lens.y;
                let distance = offset_x.hypot(offset_y);
                if distance >= LENS_RADIUS_PX {
                    continue;
                }
                let farness = distance / LENS_RADIUS_PX;
                let closeness = 1.0 - farness;
                let softness = closeness * closeness;
                let shown = softness * lens.alpha;
                let ink = shown * LENS_INK;
                self.stamp(column, row, x, y, ink);
            }
        }
    }

    /// A ring that widens and fades: the glyphs on its crest show and are
    /// pushed outwards a little.
    fn paint_ripple(&mut self, ripple: Ripple, now: f64) {
        let age = now - ripple.started_at;
        let spent = age / RIPPLE_MS;
        let life = 1.0 - spent;
        let seconds = age / 1000.0;
        let radius = seconds * RIPPLE_SPEED_PX;
        let reach = radius + RIPPLE_HALF_BAND_PX;
        let inked_reach = reach + RIPPLE_PUSH_PX;
        let patch = patch_around(ripple.x, ripple.y, inked_reach);
        self.inked.push(patch);
        let columns = cells_around(ripple.x, reach, self.width);
        let rows = cells_around(ripple.y, reach, self.height);
        for row in rows.first..=rows.last {
            for column in columns.first..=columns.last {
                let x = centre_of(column);
                let y = centre_of(row);
                let offset_x = x - ripple.x;
                let offset_y = y - ripple.y;
                let distance = offset_x.hypot(offset_y);
                let gap = (distance - radius).abs();
                if gap >= RIPPLE_HALF_BAND_PX {
                    continue;
                }
                let off_crest = gap / RIPPLE_HALF_BAND_PX;
                let crest = 1.0 - off_crest;
                let strength = crest * life;
                let push_px = strength * RIPPLE_PUSH_PX;
                let push_share = push_px / distance.max(1.0);
                let push_x = offset_x * push_share;
                let push_y = offset_y * push_share;
                let pushed_x = x + push_x;
                let pushed_y = y + push_y;
                let ink = strength * RIPPLE_INK;
                self.stamp(column, row, pushed_x, pushed_y, ink);
            }
        }
    }

    pub fn paint(&mut self, lens: Lens, ripples: &[Ripple], now: f64) {
        self.wipe();
        self.paint_lens(lens);
        for ripple in ripples {
            self.paint_ripple(*ripple, now);
        }
    }
}

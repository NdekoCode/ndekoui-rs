//! Svg drawn once into an image, then painted from a cache.

use std::cell::RefCell;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{
    App, Bounds, Canvas, Corners, Hsla, ImageSource, ImgResourceLoader, ObjectFit, Pixels,
    RenderImage, Size, Styled, Window, canvas, px,
};

use super::gradient::{Layer, RadialGradient, Recipe};
use super::shade::Shape;
use crate::look::env;

/// Drawings kept: the least used one leaves first.
const KEPT: usize = 256;
/// GPUI draws an svg at twice the scale it is given.
const RENDERER_SCALE: f32 = 2.0;
const SOFT_SCALE: f32 = 0.25;
const LARGEST_SIDE: f32 = 4096.0;
/// A gaussian blur is gone after three times its radius.
const BLUR_REACH: f32 = 3.0;
const SMALLEST: f32 = 0.5;
/// The side a light is drawn at before it is stretched.
const LIGHT_SIDE: f32 = 256.0;

struct Entry {
    key: u64,
    image: Option<Arc<RenderImage>>,
    last_use: u64,
}

#[derive(Default)]
struct Cache {
    entries: Vec<Entry>,
    clock: u64,
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::default();
}

fn cached(
    key: u64,
    scale: f32,
    window: &mut Window,
    cx: &mut App,
    svg: impl FnOnce() -> String,
) -> Option<Arc<RenderImage>> {
    let found = CACHE.with_borrow_mut(|cache| {
        cache.clock += 1;
        let clock = cache.clock;
        let entry = cache.entries.iter_mut().find(|entry| entry.key == key)?;
        entry.last_use = clock;
        Some(entry.image.clone())
    });
    if let Some(image) = found {
        return image;
    }

    let renderer = cx.svg_renderer();
    let drawing = svg();
    let image = renderer
        .render_single_frame(drawing.as_bytes(), scale / RENDERER_SCALE)
        .ok();
    let dropped = CACHE.with_borrow_mut(|cache| cache.keep(key, image.clone()));
    if let Some(dropped) = dropped {
        cx.drop_image(dropped, Some(window));
    }
    image
}

impl Cache {
    /// Adds a drawing and gives back the one that leaves.
    fn keep(&mut self, key: u64, image: Option<Arc<RenderImage>>) -> Option<Arc<RenderImage>> {
        let last_use = self.clock;
        self.entries.push(Entry {
            key,
            image,
            last_use,
        });
        let is_full = self.entries.len() > KEPT;
        if !is_full {
            return None;
        }
        let oldest = self
            .entries
            .iter()
            .enumerate()
            .min_by_key(|(_, entry)| entry.last_use)
            .map(|(index, _)| index)?;
        self.entries.swap_remove(oldest).image
    }
}

/// Never asks for an image larger than the graphics card takes.
fn bounded_scale(size: Size<Pixels>, scale: f32) -> f32 {
    let longest = f32::from(size.width.max(size.height));
    scale.min(LARGEST_SIDE / longest.max(1.0))
}

fn is_too_small(size: Size<Pixels>) -> bool {
    let smallest = px(SMALLEST);
    size.width < smallest || size.height < smallest
}

fn hash_size(size: Size<Pixels>, scale: f32, hasher: &mut impl Hasher) {
    f32::from(size.width).to_bits().hash(hasher);
    f32::from(size.height).to_bits().hash(hasher);
    scale.to_bits().hash(hasher);
}

/// Paints a background made of gradients. The corners are cut by GPUI, except under a blur.
pub(crate) fn paint_recipe(recipe: &Recipe, shape: Shape, window: &mut Window, cx: &mut App) {
    let Shape {
        bounds, corners, ..
    } = shape;
    if is_too_small(bounds.size) {
        return;
    }
    let margin = (recipe.blur * BLUR_REACH).ceil();
    let room = px(margin);
    let area = bounds.dilate(room);
    if shape.is_turned() {
        // GPUI does not turn an image: the drawing itself is turned, its corners cut.
        let drawing = recipe.svg(bounds.size, margin);
        let is_cut = recipe.blur <= 0.0;
        let drawing = if is_cut {
            cut_corners(&drawing, bounds.size, corners)
        } else {
            drawing
        };
        paint_turned(&drawing, area, shape.degrees, window, cx);
        return;
    }
    let sharp_scale = window.scale_factor();
    let wanted = if recipe.is_soft() {
        SOFT_SCALE * RENDERER_SCALE
    } else {
        sharp_scale
    };
    let scale = bounded_scale(area.size, wanted);
    let mut hasher = DefaultHasher::new();
    hash_size(bounds.size, scale, &mut hasher);
    recipe.hash_into(&mut hasher);
    let key = hasher.finish();
    let image = cached(key, scale, window, cx, || recipe.svg(bounds.size, margin));
    let has_blur = recipe.blur > 0.0;
    let corners = if has_blur {
        Corners::default()
    } else {
        corners
    };
    paint(area, corners, image, window);
}

/// Svg text seen inside round corners.
fn cut_corners(svg: &str, size: Size<Pixels>, corners: Corners<Pixels>) -> String {
    let width = f32::from(size.width);
    let height = f32::from(size.height);
    let [a, b, c, d] = [
        corners.top_left,
        corners.top_right,
        corners.bottom_right,
        corners.bottom_left,
    ]
    .map(f32::from);
    let right = width - b;
    let low_right = height - c;
    let bottom = width - c;
    let low_left = height - d;
    let edge = format!(
        "M{a} 0H{right}A{b} {b} 0 0 1 {width} {b}V{low_right}A{c} {c} 0 0 1 {bottom} {height}H{d}A{d} {d} 0 0 1 0 {low_left}V{a}A{a} {a} 0 0 1 {a} 0Z"
    );
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}"><clipPath id="round-edge"><path d="{edge}"/></clipPath><g clip-path="url(#round-edge)">{svg}</g></svg>"#
    )
}

/// Paints a soft light, drawn once at one size and stretched over `bounds`: it can grow on each
/// frame without being drawn again.
pub(crate) fn paint_light(
    light: &RadialGradient,
    bounds: Bounds<Pixels>,
    corners: Corners<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    if is_too_small(bounds.size) {
        return;
    }
    let recipe = Recipe {
        layers: vec![Layer::Radial(light.clone())],
        opacity: 1.0,
        ..Recipe::default()
    };
    let drawn = gpui::size(px(LIGHT_SIDE), px(LIGHT_SIDE));
    let scale = 1.0;
    let mut hasher = DefaultHasher::new();
    hash_size(drawn, scale, &mut hasher);
    recipe.hash_into(&mut hasher);
    let key = hasher.finish();
    let image = cached(key, scale, window, cx, || recipe.svg(drawn, 0.0));
    paint(bounds, corners, image, window);
}

fn paint(
    bounds: Bounds<Pixels>,
    corners: Corners<Pixels>,
    image: Option<Arc<RenderImage>>,
    window: &mut Window,
) {
    let Some(image) = image else {
        return;
    };
    let (seen, corners) = env::seen_in_round(bounds, corners);
    let painted = window.paint_image(seen, bounds, corners, image, 0, false);
    debug_assert!(painted.is_ok());
}

/// Paints svg text over `bounds`, drawn again only when the text, the size or the screen changes.
pub fn paint_svg(svg: &str, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    if is_too_small(bounds.size) {
        return;
    }
    let scale = bounded_scale(bounds.size, window.scale_factor());
    let mut hasher = DefaultHasher::new();
    hash_size(bounds.size, scale, &mut hasher);
    svg.hash(&mut hasher);
    let key = hasher.finish();
    let image = cached(key, scale, window, cx, || svg.to_string());
    paint(bounds, Corners::default(), image, window);
}

pub type Picture = Canvas<()>;

/// Paints svg text turned around the middle of `placed`.
fn paint_turned(
    svg: &str,
    placed: Bounds<Pixels>,
    degrees: f32,
    window: &mut Window,
    cx: &mut App,
) {
    let width = f32::from(placed.size.width);
    let height = f32::from(placed.size.height);
    let side = width.hypot(height).ceil();
    let middle = side / 2.0;
    let left = (side - width) / 2.0;
    let top = (side - height) / 2.0;
    let turned = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{side}" height="{side}"><g transform="rotate({degrees} {middle} {middle})"><svg x="{left}" y="{top}" width="{width}" height="{height}">{svg}</svg></g></svg>"#
    );
    let area = Bounds::centered_at(placed.center(), gpui::size(px(side), px(side)));
    paint_svg(&turned, area, window, cx);
}

/// An element that draws the svg written by `draw` for its size, in pixels. The second argument is
/// the text colour, `currentcolor` in CSS.
pub fn picture(draw: impl Fn(Size<Pixels>, Hsla) -> String + 'static) -> Picture {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            let ink = window.text_style().color;
            let map = env::map();
            let placed = map.upright(bounds);
            let svg = draw(placed.size, ink);
            if map.is_turned() {
                paint_turned(&svg, placed, map.degrees(), window, cx);
                return;
            }
            paint_svg(&svg, placed, window, cx);
        },
    )
    .size_full()
}

/// A picture that the user picked is a path on the machine. The others are addresses or assets of
/// the app.
pub fn source_of(source: &str) -> ImageSource {
    let path = Path::new(source);
    let is_picked = path.is_absolute() && path.is_file();
    if is_picked {
        return PathBuf::from(source).into();
    }
    source.to_string().into()
}

/// The width and the height written in the file. GPUI draws an SVG larger than it says.
pub fn natural_size(source: &str, image: &RenderImage) -> (f32, f32) {
    let drawn = image.size(0);
    let width = i32::from(drawn.width) as f32;
    let height = i32::from(drawn.height) as f32;
    let extension = Path::new(source).extension();
    let is_svg = extension.is_some_and(|extension| extension.eq_ignore_ascii_case("svg"));
    if !is_svg {
        return (width, height);
    }
    (width / RENDERER_SCALE, height / RENDERER_SCALE)
}

/// An image over a whole box, as `background-size: cover` does.
pub(crate) fn paint_cover(
    source: &str,
    bounds: Bounds<Pixels>,
    corners: Corners<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let ImageSource::Resource(resource) = source_of(source) else {
        return;
    };
    let Some(Ok(image)) = window.use_asset::<ImgResourceLoader>(&resource, cx) else {
        return;
    };
    paint_image_cover(image, bounds, corners, window);
}

pub(crate) fn paint_image_cover(
    image: Arc<RenderImage>,
    bounds: Bounds<Pixels>,
    corners: Corners<Pixels>,
    window: &mut Window,
) {
    let whole = ObjectFit::Cover.get_bounds(bounds, image.size(0));
    let (seen, corners) = env::seen_in_round(bounds, corners);
    let _ = window.paint_image(seen, whole, corners, image, 0, false);
}

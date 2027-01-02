//! The settings of a look that GPUI's `Styled` does not have.

use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AbsoluteLength, Background, BoxShadow, DefiniteLength, FontFeatures, GridPlacement, Hsla,
    Length, ObjectFit, Overflow, Pixels, RenderImage, SharedString, Styled, Visibility, px,
    relative,
};

use super::{Animation, Curve, Look, Moves, Track, Var};
use crate::paint::{ConicGradient, Edge, Layer, RadialGradient};

const UNNAMED: &str = "";

const ONE_FREE_TRACK: Range<GridPlacement> = GridPlacement::Span(1)..GridPlacement::Auto;

fn span_from(tracks: &mut Range<GridPlacement>, span: u16) {
    let has_start = matches!(tracks.start, GridPlacement::Line(_));
    if !has_start {
        tracks.start = GridPlacement::Span(span);
    }
    tracks.end = GridPlacement::Span(span);
}

/// `fn name(self, value)`, written straight into the field of the same name.
macro_rules! numbers {
    ($($name:ident: $kind:ty => $field:ident,)*) => {
        $(pub fn $name(mut self, value: $kind) -> Self {
            self.extra.$field = Some(value);
            self
        })*
    };
}

macro_rules! lengths {
    ($($name:ident: $kind:ty => $field:ident,)*) => {
        $(pub fn $name(mut self, value: impl Into<$kind>) -> Self {
            self.extra.$field = Some(value.into());
            self
        })*
    };
}

macro_rules! flags {
    ($($name:ident => $field:ident,)*) => {
        $(pub fn $name(mut self) -> Self {
            self.extra.$field = Some(true);
            self
        })*
    };
}

/// `calc(100% - 2rem)` is `w_calc(1.0, px(-32.0))`.
macro_rules! calcs {
    ($($name:ident => $field:ident,)*) => {
        $(pub fn $name(mut self, share: f32, offset: impl Into<Pixels>) -> Self {
            self.extra.$field = Some((share, offset.into()));
            self.is_live = true;
            self
        })*
    };
}

/// Rings and outlines take no room and never sit under a see-through element.
impl Look {
    lengths! {
        ring_width: Pixels => ring_width,
        ring_color: Hsla => ring_color,
        ring_offset_width: Pixels => ring_offset_width,
        ring_offset_color: Hsla => ring_offset_color,
        inset_ring_width: Pixels => inset_ring_width,
        inset_ring_color: Hsla => inset_ring_color,
        outline_width: Pixels => outline_width,
        outline_color: Hsla => outline_color,
        outline_offset: Pixels => outline_offset,
        container_named: SharedString => container,
        group: SharedString => group,
        peer: SharedString => peer,
        content: SharedString => content,
    }

    numbers! {
        scale_x: f32 => scale_x,
        scale_y: f32 => scale_y,
        rotate: f32 => rotate,
        tracking: f32 => tracking,
        transition_duration: u64 => ms,
        transition_delay: u64 => delay,
        transition_curve: Curve => curve,
        animation_duration: u64 => animation_ms,
        animation_delay: u64 => animation_delay,
        order: i32 => order,
        z: i32 => z,
        stroke_width_number: f32 => stroke_width,
        stroke_offset: f32 => stroke_offset,
    }

    flags! {
        ring_inset => ring_inset,
        grain => grain,
        bg_text_gradient => has_gradient_text,
        animation_paused => is_paused,
        rounded_inherit => inherits_radius,
        rounded_t_inherit => inherits_top_radius,
        pointer_events_none => ignores_pointer,
    }

    calcs! {
        w_calc => calc_width,
        h_calc => calc_height,
        min_w_calc => calc_min_width,
        min_h_calc => calc_min_height,
        max_w_calc => calc_max_width,
        max_h_calc => calc_max_height,
    }

    pub fn ring(self, width: impl Into<Pixels>, color: impl Into<Hsla>) -> Self {
        self.ring_width(width).ring_color(color)
    }

    pub fn ring_offset(self, width: impl Into<Pixels>, color: impl Into<Hsla>) -> Self {
        self.ring_offset_width(width).ring_offset_color(color)
    }

    pub fn inset_ring(self, width: impl Into<Pixels>, color: impl Into<Hsla>) -> Self {
        self.inset_ring_width(width).inset_ring_color(color)
    }

    pub fn outline(self, width: impl Into<Pixels>, color: impl Into<Hsla>) -> Self {
        self.outline_width(width).outline_color(color)
    }

    /// The list as CSS writes it: the first one is on top, and the blur is the CSS number.
    /// Every other shadow of a look, `shadow_md()` for one, is read the same way.
    pub fn shadow_css(mut self, shadows: &[BoxShadow]) -> Self {
        self.style.box_shadow = Some(shadows.to_vec());
        self
    }

    /// `relative(0.5)` is half of the element's own size.
    pub fn translate(self, x: impl Into<DefiniteLength>, y: impl Into<DefiniteLength>) -> Self {
        self.translate_x(x).translate_y(y)
    }

    pub fn translate_x(mut self, x: impl Into<DefiniteLength>) -> Self {
        self.extra.x = Some(x.into());
        self.extra.x_offset = Some(px(0.0));
        self
    }

    pub fn translate_y(mut self, y: impl Into<DefiniteLength>) -> Self {
        self.extra.y = Some(y.into());
        self.extra.y_offset = Some(px(0.0));
        self
    }

    /// `-translate-x-[calc(100%+1rem)]` is `translate_x_calc(-1.0, px(-16.0))`.
    pub fn translate_x_calc(mut self, share: f32, offset: impl Into<Pixels>) -> Self {
        self.extra.x = Some(relative(share));
        self.extra.x_offset = Some(offset.into());
        self
    }

    pub fn translate_y_calc(mut self, share: f32, offset: impl Into<Pixels>) -> Self {
        self.extra.y = Some(relative(share));
        self.extra.y_offset = Some(offset.into());
        self
    }

    /// `clip-path: inset(..)`: the shares of the box cut from each side, clockwise from the top.
    pub fn clip(mut self, top: f32, right: f32, bottom: f32, left: f32) -> Self {
        self.extra.clip = Some([top, right, bottom, left]);
        self
    }

    /// `overflow-x: clip`: cuts the sides, and lets the shadows out above and below. It cuts the ring of the box too.
    pub fn overflow_x_clip(self) -> Self {
        self.clip(-1.0, 0.0, -1.0, 0.0)
    }

    pub fn scale(self, scale: f32) -> Self {
        self.scale_x(scale).scale_y(scale)
    }

    /// The fixed point of a scale and a turn, in shares of the box: `(0.5, 0.5)` unless told.
    pub fn origin(mut self, x: f32, y: f32) -> Self {
        self.extra.origin = Some((x, y));
        self
    }

    pub fn blur(mut self, radius: impl Into<Pixels>) -> Self {
        self.extra.blur = Some(radius.into().into());
        self
    }

    pub fn backdrop_blur(mut self, radius: impl Into<Pixels>) -> Self {
        self.extra.backdrop_blur = Some(radius.into().into());
        self
    }
}

/// Backgrounds. Several gradients in one look pile up, the first one on top.
impl Look {
    fn layer(mut self, layer: Layer) -> Self {
        self.extra.layers.get_or_insert_default().push(layer);
        self
    }

    /// CSS degrees: 180 goes to the bottom, 90 to the right.
    pub fn gradient(self, degrees: f32, stops: &[(Hsla, f32)]) -> Self {
        self.layer(Layer::Linear(degrees, stops.to_vec()))
    }

    pub fn radial(self, gradient: RadialGradient) -> Self {
        self.layer(Layer::Radial(gradient))
    }

    pub fn conic(self, gradient: ConicGradient) -> Self {
        self.layer(Layer::Conic(gradient))
    }

    pub fn no_gradient(mut self) -> Self {
        self.extra.layers = Some(Vec::new());
        self
    }

    /// Stripes over the background.
    pub fn hatch(mut self, hatch: Background) -> Self {
        self.extra.hatch = Some(hatch);
        self
    }

    /// An image that covers the background, cut at the edges of the box.
    pub fn picture(mut self, source: impl Into<SharedString>) -> Self {
        self.extra.picture = Some(source.into());
        self
    }

    /// The same for an image that is already read, such as a moment of a clip.
    pub fn image(mut self, image: Arc<RenderImage>) -> Self {
        self.extra.image = Some(image);
        self
    }

    /// Transparent up to `from`, opaque after `to`, measured from that side. Once per side.
    pub fn mask_fade(
        mut self,
        side: Edge,
        from: impl Into<DefiniteLength>,
        to: impl Into<DefiniteLength>,
    ) -> Self {
        let fade = (side, from.into(), to.into());
        self.extra.fades.get_or_insert_default().push(fade);
        self
    }

    pub fn no_mask(mut self) -> Self {
        self.extra.fades = Some(Vec::new());
        self
    }
}

/// Transitions and animations.
impl Look {
    pub fn transition(mut self, moves: Moves, ms: u64, curve: Curve) -> Self {
        self.extra.ms = Some(ms);
        self.extra.curve = Some(curve);
        self.transition_moves(moves)
    }

    pub fn transition_moves(mut self, moves: Moves) -> Self {
        self.extra.moves = Some(moves);
        self.is_live = true;
        self
    }

    pub fn no_transition(mut self) -> Self {
        self.extra.moves = Some(Moves::NONE);
        self
    }

    pub fn animate(mut self, animation: Animation) -> Self {
        self.extra.animation = Some(animation);
        self.is_live = true;
        self
    }
}

/// Layout.
impl Look {
    /// The element's width can be asked by the looks below it.
    pub fn container(self) -> Self {
        self.container_named(UNNAMED)
    }

    /// Columns of different sizes.
    pub fn grid_columns(mut self, columns: &[Track]) -> Self {
        self.extra.columns = Some(columns.to_vec());
        self.is_live = true;
        self
    }

    /// Rows of different sizes.
    pub fn grid_lines(mut self, lines: &[Track]) -> Self {
        self.extra.lines = Some(lines.to_vec());
        self.is_live = true;
        self
    }

    /// `repeat(auto-fill, minmax(least, 1fr))`.
    pub fn grid_fill(mut self, least: impl Into<AbsoluteLength>) -> Self {
        self.extra.fill_min = Some(least.into());
        self.is_live = true;
        self.grid()
    }

    /// As wide as its content: a stretched element stops stretching.
    pub fn w_fit(mut self) -> Self {
        self.style.size.width = Some(Length::Auto);
        self.extra.fits_width = Some(true);
        self
    }

    /// `inline-flex`: a block or the cell of a table does not stretch it, a flex box or a grid does.
    /// Words with a background in a sentence: it is as tall as the letters, not as the line.
    pub fn hugs_letters(mut self) -> Self {
        self.extra.hugs_letters = Some(true);
        self
    }

    pub fn hugs(mut self) -> Self {
        self.extra.hugs = Some(true);
        self
    }

    pub fn h_fit(mut self) -> Self {
        self.style.size.height = Some(Length::Auto);
        self.extra.fits_height = Some(true);
        self
    }

    pub fn min_w_fit(self) -> Self {
        self.flex_shrink_0()
    }

    pub fn fixed(mut self) -> Self {
        self.extra.is_fixed = Some(true);
        self.is_live = true;
        self.absolute()
    }

    pub fn sticky(mut self) -> Self {
        self.extra.is_sticky = Some(true);
        self.relative()
    }

    pub fn overflow_x_scroll(mut self) -> Self {
        self.style.overflow.x = Some(Overflow::Scroll);
        self
    }

    pub fn overflow_y_scroll(mut self) -> Self {
        self.style.overflow.y = Some(Overflow::Scroll);
        self
    }

    pub fn overflow_scroll(self) -> Self {
        self.overflow_x_scroll().overflow_y_scroll()
    }

    pub fn overflow_visible(mut self) -> Self {
        self.style.overflow.x = Some(Overflow::Visible);
        self.style.overflow.y = Some(Overflow::Visible);
        self
    }

    pub fn object_fit(mut self, fit: ObjectFit) -> Self {
        let build: Rc<dyn Fn() -> ObjectFit> = match fit {
            ObjectFit::Fill => Rc::new(|| ObjectFit::Fill),
            ObjectFit::Contain => Rc::new(|| ObjectFit::Contain),
            ObjectFit::Cover => Rc::new(|| ObjectFit::Cover),
            ObjectFit::ScaleDown => Rc::new(|| ObjectFit::ScaleDown),
            ObjectFit::None => Rc::new(|| ObjectFit::None),
        };
        self.extra.object_fit = Some(build);
        self
    }

    /// Read by the screen reader, seen by nobody.
    ///
    /// It still takes the focus and the keys. `visible` shows it again.
    pub fn sr_only(self) -> Self {
        let mut look = self.absolute().size(px(1.0)).overflow_hidden();
        look.style.visibility = Some(Visibility::Hidden);
        look.extra.is_for_readers = Some(true);
        look
    }
}

/// Text.
impl Look {
    /// The colour of the line under or through the text, whichever it has.
    pub fn text_decoration_color(mut self, color: impl Into<Hsla>) -> Self {
        self.extra.decoration_color = Some(color.into());
        self
    }

    /// A row whose texts break their lines with the elements beside them.
    pub(crate) fn words(mut self) -> Self {
        self.extra.is_inline = Some(true);
        self
    }

    /// Digits of one width.
    pub fn tabular(mut self) -> Self {
        let features = vec![("tnum".to_string(), 1)];
        self.style.text.font_features = Some(FontFeatures(features.into()));
        self
    }

    /// As many rows, from the one `row_start` gave when it is written before.
    pub fn row_span(mut self, span: u16) -> Self {
        let place = self.style.grid_location.get_or_insert_default();
        span_from(&mut place.row, span);
        self
    }

    pub fn col_span(mut self, span: u16) -> Self {
        let place = self.style.grid_location.get_or_insert_default();
        span_from(&mut place.column, span);
        self
    }

    /// The free cell again, over a line that the look asked for before: a plain `Auto` says nothing.
    pub fn row_start_auto(mut self) -> Self {
        let place = self.style.grid_location.get_or_insert_default();
        place.row = ONE_FREE_TRACK;
        self
    }

    pub fn col_start_auto(mut self) -> Self {
        let place = self.style.grid_location.get_or_insert_default();
        place.column = ONE_FREE_TRACK;
        self
    }

    /// Cuts the text after some lines, with "…" at the end.
    pub fn line_clamp(self, lines: usize) -> Self {
        Styled::line_clamp(self, lines).text_ellipsis()
    }

    /// Lines of about the same length.
    pub fn balance(mut self) -> Self {
        self.extra.is_balanced = Some(true);
        let white_space = &mut self.style.text.white_space;
        white_space.get_or_insert(gpui::WhiteSpace::Normal);
        self
    }

    /// GPUI text is never selected unless it is made to be.
    pub fn select_none(self) -> Self {
        self
    }
}

/// Svg shapes.
impl Look {
    pub fn fill(mut self, color: impl Into<Hsla>) -> Self {
        self.extra.fill = Some(Some(color.into()));
        self
    }

    pub fn fill_none(mut self) -> Self {
        self.extra.fill = Some(None);
        self
    }

    pub fn stroke(mut self, color: impl Into<Hsla>) -> Self {
        self.extra.stroke = Some(Some(color.into()));
        self
    }

    pub fn stroke_none(mut self) -> Self {
        self.extra.stroke = Some(None);
        self
    }

    pub fn stroke_width(self, width: impl Into<Pixels>) -> Self {
        self.stroke_width_number(width.into().into())
    }

    pub fn stroke_dash(mut self, dash: &[f32]) -> Self {
        self.extra.stroke_dash = Some(dash.to_vec());
        self
    }
}

impl Look {
    /// A CSS variable, seen by the element and everything below it.
    pub fn var(mut self, name: &'static str, value: impl Into<Var>) -> Self {
        self.vars.push((name, value.into()));
        self
    }
}

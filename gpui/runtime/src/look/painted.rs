//! The look of an svg shape: it has states and glides, and no box.

use std::rc::Rc;

use gpui::{AbsoluteLength, App, DefiniteLength, Hsla, Pixels, SharedString, Size, Window, px};

use super::draw::{Facts, settle};
use super::env::{self, Live};
use super::{Extra, Look};
use crate::theme::theme;

pub(crate) struct Painted {
    pub fill: Option<Option<Hsla>>,
    pub stroke: Option<Option<Hsla>>,
    pub stroke_width: Option<f32>,
    pub dash: Vec<f32>,
    pub dash_offset: f32,
    pub opacity: f32,
    pub color: Option<Hsla>,
    pub pose: ShapePose,
}

/// Where a shape is moved, turned and scaled. A pixel is a unit of the drawing.
#[derive(Default)]
pub(crate) struct ShapePose {
    shift: (Option<DefiniteLength>, Option<DefiniteLength>),
    offset: (Pixels, Pixels),
    scale: (f32, f32),
    degrees: f32,
    origin: (f32, f32),
}

impl ShapePose {
    fn of(extra: &Extra) -> Self {
        let scale_x = extra.scale_x.unwrap_or(1.0);
        let scale_y = extra.scale_y.unwrap_or(1.0);
        Self {
            shift: (extra.x, extra.y),
            offset: (
                extra.x_offset.unwrap_or_default(),
                extra.y_offset.unwrap_or_default(),
            ),
            scale: (scale_x, scale_y),
            degrees: extra.rotate.unwrap_or_default(),
            // As in svg, the fixed point is the corner of the drawing unless told.
            origin: extra.origin.unwrap_or_default(),
        }
    }

    /// The svg `transform` in a drawing of that size, `None` when the shape stays as it is.
    pub fn transform(&self, view: Size<f32>, rem: Pixels) -> Option<String> {
        let x = distance(self.shift.0, view.width, rem) + f32::from(self.offset.0);
        let y = distance(self.shift.1, view.height, rem) + f32::from(self.offset.1);
        let (scale_x, scale_y) = self.scale;
        let degrees = self.degrees;
        let is_still = x == 0.0 && y == 0.0;
        let is_upright = degrees == 0.0 && self.scale == (1.0, 1.0);
        if is_still && is_upright {
            return None;
        }
        let across = self.origin.0 * view.width;
        let down = self.origin.1 * view.height;
        let start_x = x + across;
        let start_y = y + down;
        Some(format!(
            "translate({start_x} {start_y}) rotate({degrees}) scale({scale_x} {scale_y}) translate({} {})",
            -across, -down
        ))
    }
}

fn distance(length: Option<DefiniteLength>, whole: f32, rem: Pixels) -> f32 {
    let Some(length) = length else {
        return 0.0;
    };
    let whole = AbsoluteLength::Pixels(px(whole));
    f32::from(length.to_pixels(whole, rem))
}

/// Called in a render. `index` tells the shapes of one drawing apart.
pub(crate) fn use_painted(
    index: usize,
    look: Look,
    data: &[SharedString],
    window: &mut Window,
    cx: &mut App,
) -> Painted {
    let live = window.with_global_id(("shape", index).into(), |id, window| {
        window.with_element_state::<Rc<Live>, _>(id, |live, _| {
            let live = live.unwrap_or_default();
            (live.clone(), live)
        })
    });
    let frame = env::frame();
    let is_still = cx.reduce_motion();
    let facts = Facts {
        live: Some(&live),
        spot: None,
        frame: frame.as_deref(),
        peers: None,
        data,
        is_empty: true,
        is_still,
        window_width: window.viewport_size().width.into(),
        is_dark: theme().is_dark,
    };
    let (plain, is_running) = settle(look, &facts, window);
    if is_running {
        window.request_animation_frame();
    }
    let extra = plain.extra;
    let pose = ShapePose::of(&extra);
    Painted {
        pose,
        fill: extra.fill,
        stroke: extra.stroke,
        stroke_width: extra.stroke_width,
        dash: extra.stroke_dash.unwrap_or_default(),
        dash_offset: extra.stroke_offset.unwrap_or_default(),
        opacity: plain.style.opacity.unwrap_or(1.0),
        color: plain.style.text.color,
    }
}

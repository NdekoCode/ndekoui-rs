//! The look of an svg shape: it has states and glides, and no box.

use std::rc::Rc;

use gpui::{App, Hsla, SharedString, Window};

use super::Look;
use super::draw::{Facts, settle};
use super::env::{self, Live};
use crate::theme::theme;

pub(crate) struct Painted {
    pub fill: Option<Option<Hsla>>,
    pub stroke: Option<Option<Hsla>>,
    pub stroke_width: Option<f32>,
    pub dash: Vec<f32>,
    pub dash_offset: f32,
    pub opacity: f32,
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
    Painted {
        fill: extra.fill,
        stroke: extra.stroke,
        stroke_width: extra.stroke_width,
        dash: extra.stroke_dash.unwrap_or_default(),
        dash_offset: extra.stroke_offset.unwrap_or_default(),
        opacity: plain.style.opacity.unwrap_or(1.0),
    }
}

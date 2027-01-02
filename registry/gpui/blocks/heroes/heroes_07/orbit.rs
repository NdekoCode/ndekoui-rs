use std::f64::consts::TAU;

use gpui::Rems;
use ndekoui_gpui::frames::use_running_time;
use ndekoui_gpui::motion::{InViewOptions, use_in_view_within};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::visibility::use_document_visible;

use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::data::{INNER_RING, OUTER_RING, Ring, RingId};

const FULL_TURN: f64 = 360.0;

const MS_PER_SECOND: f64 = 1000.0;

const VIEW: InViewOptions = InViewOptions {
    margin: None,
    amount: 0.1,
    once: false,
};

/// The widest a ring gets, then the share of the stage it takes and what it leaves around.
fn ring_side_of(id: RingId) -> (Rems, f32, Rems) {
    match id {
        RingId::Outer => (rems(35.0), 100.0, rems(2.5)),
        RingId::Inner => (rems(24.0), 68.5, rems(1.7)),
    }
}

fn ring_look(id: RingId, rem: Pixels) -> Look {
    let (widest, share, around) = ring_side_of(id);
    let widest = widest.to_pixels(rem);
    let around = around.to_pixels(rem);
    let ink = theme().foreground.opacity(0.15);
    Look::new()
        .absolute()
        .top(relative(0.5))
        .left(relative(0.5))
        .translate(relative(-0.5), relative(-0.5))
        .rounded_full()
        .border_1()
        .border_dashed()
        .border_color(ink)
        .using(move |look, vars| {
            let room = vars.cqw(share) - around;
            look.size(room.min(widest))
        })
}

/// The middle of an app on its ring, as shares of the side of the ring.
fn place_of(index: usize, count: usize, start_degrees: f64, turned: f64) -> (f32, f32) {
    let own_share = index as f64 / count as f64;
    let share = start_degrees / FULL_TURN + own_share + turned;
    let angle = share * TAU;
    let left = 0.5 + 0.5 * angle.cos();
    let top = 0.5 + 0.5 * angle.sin();
    (left as f32, top as f32)
}

/// The part of a turn done, backwards for a ring that is reversed.
fn turned_of(ring: &Ring, elapsed_ms: f64) -> f64 {
    let turns = elapsed_ms / (ring.turn_seconds * MS_PER_SECOND);
    let share = turns.fract();
    if ring.is_reversed {
        return -share;
    }
    share
}

/// The apps keep upright while the ring turns.
struct RingView {
    key: Key,
    ring: &'static Ring,
    is_playing: bool,
}

component!(RingView);

impl RenderOnce for RingView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ring = self.ring;
        let is_turning = self.is_playing && !prefers_reduced_motion(cx);
        let elapsed = use_running_time(window, cx, is_turning);
        let turned = turned_of(ring, elapsed);
        let count = ring.apps.len();
        let tiles = ring.apps.iter().enumerate().map(move |(index, app)| {
            let (left, top) = place_of(index, count, ring.start_degrees, turned);
            let place = Look::new()
                .absolute()
                .left(relative(left))
                .top(relative(top))
                .translate(relative(-0.5), relative(-0.5));
            let tile = BrandTile::new().brand(app.brand).size(BrandTileSize::Xxl);
            div().id(app.id).look(place).child(tile)
        });
        let look = ring_look(ring.id, window.rem_size());
        div().look(look).children(tiles)
    }
}

pub struct Orbit {
    key: Key,
}

component!(Orbit);
ndekoui_gpui::default_new!(Orbit);

impl Orbit {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Orbit {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let view = use_in_view_within(window, cx, VIEW);
        let is_window_shown = use_document_visible(window, cx);
        let is_playing = view.is_in_view() && is_window_shown();
        let rings = [&OUTER_RING, &INNER_RING].map(|ring| {
            let ring_view = RingView {
                key: Key::here(),
                ring,
                is_playing,
            };
            ring_view.key(ring.apps[0].id)
        });
        div()
            .look(Look::new().absolute().inset_0())
            .data("aria-hidden", true)
            .children(rings)
            .child(view.probe())
    }
}

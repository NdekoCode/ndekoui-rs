use std::f64::consts::PI;

use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::visibility::use_in_view;
use ndekoui_leptos::{cn, js_cos, js_sin, use_prefers_reduced_motion};

use crate::components::hooks::use_agent_run::use_document_visible;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::data::{App, INNER_RING, OUTER_RING, Ring, RingId};

const FULL_TURN: f64 = 360.0;

/// The orbit plays once a tenth of it is on screen.
const IN_VIEW_SHARE: f64 = 0.1;

const RING: &str = "border-foreground/15 absolute top-1/2 left-1/2 aspect-square -translate-1/2 rounded-full border border-dashed";

fn ring_size_of(id: RingId) -> &'static str {
    match id {
        RingId::Outer => "w-[min(35rem,calc(100cqw_-_2.5rem))]",
        RingId::Inner => "w-[min(24rem,calc(68.5cqw_-_1.7rem))]",
    }
}

/// Where the tile at `index` of `count` sits on its circle, as `left` and
/// `top` written with one decimal.
fn place_of(index: usize, count: usize, start_degrees: f64) -> String {
    let share = FULL_TURN / count as f64;
    let degrees = start_degrees + share * index as f64;
    let radians = degrees * PI / 180.0;
    let left = 50.0 + 50.0 * js_cos(radians);
    let top = 50.0 + 50.0 * js_sin(radians);
    format!("left:{left:.1}%;top:{top:.1}%")
}

fn direction_of(is_reversed: bool) -> &'static str {
    if is_reversed {
        return "reverse";
    }
    "normal"
}

fn play_state_of(is_playing: bool) -> &'static str {
    if is_playing {
        return "running";
    }
    "paused"
}

fn spin_class_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "";
    }
    "animate-spin"
}

fn spin_style_of(seconds: f64, is_reversed: bool, is_playing: bool) -> String {
    let direction = direction_of(is_reversed);
    let play_state = play_state_of(is_playing);
    format!(
        "animation-duration:{seconds}s;animation-direction:{direction};animation-play-state:{play_state}"
    )
}

fn tile_of(
    (index, app): (usize, &'static App),
    ring: &'static Ring,
    is_playing: Signal<bool>,
    should_reduce_motion: Signal<bool>,
) -> impl IntoView + use<> {
    let count = ring.apps.len();
    let place = place_of(index, count, ring.start_degrees);
    let tile_style = move || spin_style_of(ring.turn_seconds, !ring.is_reversed, is_playing.get());
    let tile_class = move || {
        let spin_class = spin_class_of(should_reduce_motion.get());
        cn(&["block", spin_class])
    };
    view! {
        <span style=place class="absolute -translate-x-1/2 -translate-y-1/2">
            <span style=tile_style class=tile_class>
                <BrandTile brand=app.brand size=BrandTileSize::Xxl />
            </span>
        </span>
    }
}

/// The circle turns one way and each tile turns back the other way at the
/// same speed, so the marks stay upright.
#[component]
fn RingView(
    ring: &'static Ring,
    is_playing: Signal<bool>,
    should_reduce_motion: Signal<bool>,
) -> impl IntoView {
    let ring_style = move || spin_style_of(ring.turn_seconds, ring.is_reversed, is_playing.get());
    let ring_class = move || {
        let spin_class = spin_class_of(should_reduce_motion.get());
        cn(&[RING, ring_size_of(ring.id), spin_class])
    };
    let tiles = ring.apps.iter().enumerate();
    let tiles = tiles.map(move |entry| tile_of(entry, ring, is_playing, should_reduce_motion));
    let tiles = tiles.collect_view();
    view! {
        <div style=ring_style class=ring_class>
            {tiles}
        </div>
    }
}

/// The apps the assistant reads, on two dashed rings turning in opposite
/// directions behind the prompt. They turn only while on screen in a
/// shown tab, and stand still under reduced motion.
#[component]
pub fn Orbit() -> impl IntoView {
    let node = NodeRef::<html::Div>::new();
    let is_in_view = use_in_view(node, IN_VIEW_SHARE);
    let is_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_playing = Signal::derive(move || {
        let is_on_screen = is_in_view.get();
        let is_tab_shown = is_visible.get();
        is_on_screen && is_tab_shown
    });
    view! {
        <div node_ref=node aria-hidden="true" class="absolute inset-0">
            <RingView
                ring=&OUTER_RING
                is_playing=is_playing
                should_reduce_motion=should_reduce_motion
            />
            <RingView
                ring=&INNER_RING
                is_playing=is_playing
                should_reduce_motion=should_reduce_motion
            />
        </div>
    }
}

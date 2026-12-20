use std::f64::consts::PI;

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::{cn, js_cos, js_sin, use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_agent_run::use_document_visible;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::data::{INNER_RING, OUTER_RING, Ring, RingId};

const FULL_TURN: f64 = 360.0;

const RING: &str = "border-foreground/15 absolute top-1/2 left-1/2 aspect-square -translate-1/2 rounded-full border border-dashed";

/// Where the script takes the mark of the orbit.
const MARK_SLOT: &str = "__MARK__";

/// Sends whether a tenth of the orbit is on screen each time it crosses
/// that share, until it receives anything. It waits up to a second of
/// frames for the orbit, whose mark comes only once it has mounted.
const WATCH_VIEW: &str = r#"
let element = null;
for (let frame = 0; frame < 60 && !element; frame += 1) {
  await new Promise(requestAnimationFrame);
  element = document.querySelector(`[data-ndekoui-orbit="__MARK__"]`);
}
if (!element) {
  return;
}
function follow(entries) {
  const latest = entries.at(-1);
  if (latest) {
    dioxus.send(latest.isIntersecting);
  }
}
const observer = new IntersectionObserver(follow, { threshold: 0.1 });
observer.observe(element);
await dioxus.recv();
observer.disconnect();
"#;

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

/// The orbit's mark, once it has mounted, so the server render has none.
fn orbit_mark_of(has_mounted: bool, mark: &str) -> Option<String> {
    if !has_mounted {
        return None;
    }
    Some(mark.to_string())
}

/// Stops watching when the orbit goes away.
struct ViewWatch {
    watch: Eval,
}

impl Drop for ViewWatch {
    fn drop(&mut self) {
        // Any message stops the script, and a page already gone has
        // nothing left to stop.
        let _ = self.watch.send(false);
    }
}

async fn follow_view(mark: String, mut is_in_view: Signal<bool>) {
    let script = WATCH_VIEW.replace(MARK_SLOT, &mark);
    let watch = document::eval(&script);
    let mut view = ViewWatch { watch };
    loop {
        let received = view.watch.recv::<bool>().await;
        let Ok(is_shown) = received else {
            break;
        };
        is_in_view.set(is_shown);
    }
}

/// The circle turns one way and each tile turns back the other way at the
/// same speed, so the marks stay upright.
#[component]
fn RingView(ring: &'static Ring, is_playing: bool, should_reduce_motion: bool) -> Element {
    let spin_class = spin_class_of(should_reduce_motion);
    let ring_style = spin_style_of(ring.turn_seconds, ring.is_reversed, is_playing);
    let tile_style = spin_style_of(ring.turn_seconds, !ring.is_reversed, is_playing);
    let ring_class = cn(&[RING, ring_size_of(ring.id), spin_class]);
    let tile_class = cn(&["block", spin_class]);
    let count = ring.apps.len();
    rsx! {
        div { style: ring_style, class: ring_class,
            for (index, app) in ring.apps.iter().enumerate() {
                span {
                    key: "{app.id}",
                    style: place_of(index, count, ring.start_degrees),
                    class: "absolute -translate-x-1/2 -translate-y-1/2",
                    span { style: tile_style.clone(), class: tile_class.clone(),
                        BrandTile { brand: app.brand, size: BrandTileSize::Xxl }
                    }
                }
            }
        }
    }
}

/// The apps the assistant reads, on two dashed rings turning in opposite
/// directions behind the prompt. They turn only while on screen in a
/// shown tab, and stand still under reduced motion.
#[component]
pub fn Orbit() -> Element {
    let mark = use_id();
    let mut is_mounted = use_signal(|| false);
    let is_in_view = use_signal(|| false);
    let is_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    let watched = mark.clone();
    // Effects run after mount, and never on the server.
    use_effect(move || {
        let has_mounted = is_mounted();
        if !has_mounted {
            return;
        }
        spawn(follow_view(watched.clone(), is_in_view));
    });
    let is_on_screen = is_in_view();
    let is_tab_shown = is_visible();
    let is_playing = is_on_screen && is_tab_shown;
    let orbit_mark = orbit_mark_of(is_mounted(), &mark);
    rsx! {
        div {
            "data-ndekoui-orbit": orbit_mark,
            onmounted: move |_| is_mounted.set(true),
            "aria-hidden": "true",
            class: "absolute inset-0",
            RingView {
                ring: &OUTER_RING,
                is_playing,
                should_reduce_motion: should_reduce_motion(),
            }
            RingView {
                ring: &INNER_RING,
                is_playing,
                should_reduce_motion: should_reduce_motion(),
            }
        }
    }
}

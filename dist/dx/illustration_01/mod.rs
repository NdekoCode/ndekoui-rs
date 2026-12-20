use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use self::parts::geometry::{nearest_angle_of, percent_of, radians_of};
use self::parts::models::{CHATGPT, CLAUDE, DEEPSEEK, GEMINI, MISTRAL, SceneModel};
use self::parts::use_scene_frames::{SceneFrame, use_scene_frames};
use self::parts::use_scene_play::use_scene_play;
use crate::components::motion_word_roll::WordRoll;
use crate::components::brand_tile::{BrandTile, BrandTileSize};
use crate::components::mesh_tile::MeshTile;

/// Where the hand from the agent points: the model it hands to, and the
/// angle it turned to, kept so the next turn takes the short way round.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Link {
    index: usize,
    angle: f64,
}

const FULL_TURN_DEG: f64 = 360.0;

const TOP_OF_ORBIT_DEG: f64 = -90.0;

const DEFAULT_ORBIT_SECONDS: u32 = 48;

const DEFAULT_HAND_OVER_MS: u64 = 3200;

const FRAME_CLASS: &str = "relative aspect-square w-full max-w-[20rem]";

const ORBIT_CLASS: &str = "hairline-ring ring-border absolute inset-[12%] animate-spin rounded-full motion-reduce:animate-none";

const HAND_CLASS: &str = "from-primary/0 to-primary absolute top-1/2 left-1/2 -mt-px h-0.5 w-1/2 origin-left rounded-full bg-linear-to-r transition-transform duration-700 ease-(--ease-in-out-strong)";

const ACTIVE_RING_CLASS: &str = "ring-primary absolute -inset-1 rounded-[14px] opacity-0 ring-[1.5px] transition-opacity duration-300 ease-(--ease-out-strong) data-[active=true]:opacity-100";

const AGENT_CLASS: &str =
    "absolute top-1/2 left-1/2 size-12 -translate-x-1/2 -translate-y-1/2 rounded-[14px]";

const VIA_CLASS: &str = "bg-card hairline-ring ring-border absolute top-1/2 left-1/2 mt-9 flex h-6 -translate-x-1/2 items-center gap-1 rounded-full px-2.5 text-xs whitespace-nowrap shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn slot_angle_of(index: usize, count: usize) -> f64 {
    let step = FULL_TURN_DEG / count as f64;
    let turned = step * index as f64;
    TOP_OF_ORBIT_DEG + turned
}

fn slot_place_of(index: usize, count: usize) -> String {
    let degrees = slot_angle_of(index, count);
    let angle = radians_of(degrees);
    let across = 0.5 + angle.cos() * 0.5;
    let down = 0.5 + angle.sin() * 0.5;
    let left = percent_of(across);
    let top = percent_of(down);
    format!("left:{left};top:{top}")
}

fn play_state_of(is_playing: bool) -> &'static str {
    if is_playing {
        return "running";
    }
    "paused"
}

fn turn_style_of(orbit_seconds: u32, is_playing: bool, direction: &str) -> String {
    let play_state = play_state_of(is_playing);
    format!(
        "animation-duration:{orbit_seconds}s;animation-play-state:{play_state};animation-direction:{direction}"
    )
}

fn hand_overs_of(count: usize, hold_ms: u64) -> Vec<SceneFrame<usize>> {
    let frame_count = count.max(1);
    (0..frame_count)
        .map(|index| SceneFrame {
            state: index,
            hold_ms,
        })
        .collect()
}

fn label_of(agent_name: &str, models: &[SceneModel], active: &SceneModel) -> String {
    let names: Vec<&str> = models.iter().map(|model| model.name).collect();
    let list = names.join(", ");
    let using = active.name;
    format!("{agent_name} can hand a step to {list}. It is using {using}")
}

/// The link after a hand over to `active_index`: the same while the
/// model stays, else turned the short way round to the new model.
fn link_after(last: Link, active_index: usize, slot_count: usize) -> Link {
    let has_handed_over = last.index != active_index;
    if !has_handed_over {
        return last;
    }
    let target = slot_angle_of(active_index, slot_count);
    let angle = nearest_angle_of(target, last.angle);
    Link {
        index: active_index,
        angle,
    }
}

/// An agent in the middle of a slow orbit of models. A hand from the
/// agent turns to the model it hands the step to, and the line under the
/// agent rolls to that model's name. It holds off screen and in a hidden
/// tab, and rests on the first model under reduced motion.
#[component]
fn ModelOrbit(
    agent_name: &'static str,
    models: &'static [SceneModel],
    /// How long the agent stays with a model, in milliseconds.
    #[props(default = DEFAULT_HAND_OVER_MS)]
    hand_over_ms: u64,
    /// One turn of the orbit, in seconds.
    #[props(default = DEFAULT_ORBIT_SECONDS)]
    orbit_seconds: u32,
    #[props(into)] class: Option<String>,
) -> Element {
    let play = use_scene_play();
    let count = models.len();
    let slot_count = count.max(1);
    let hand_overs = use_hook(|| hand_overs_of(count, hand_over_ms));
    let active_index = use_scene_frames(&hand_overs, play.is_playing, play.is_still);
    let mut link = use_hook(|| {
        CopyValue::new(Link {
            index: 0,
            angle: TOP_OF_ORBIT_DEG,
        })
    });
    let last = *link.peek();
    let current = link_after(last, active_index, slot_count);
    link.set(current);
    let Some(active) = models.get(active_index) else {
        return rsx! {};
    };
    let names: Vec<String> = models.iter().map(|model| model.name.to_string()).collect();
    let label = label_of(agent_name, models, active);
    let turn = turn_style_of(orbit_seconds, play.is_playing, "normal");
    let counter_turn = turn_style_of(orbit_seconds, play.is_playing, "reverse");
    let angle = current.angle;
    let caller_class = class.unwrap_or_default();
    let frame_class = cn(&[FRAME_CLASS, &caller_class]);
    rsx! {
        div {
            role: "img",
            aria_label: label,
            class: frame_class,
            "data-ndekoui-scene-play": play.mark(),
            onmounted: move |event| play.on_mounted(event),
            div { style: turn, class: ORBIT_CLASS,
                span { style: "transform:rotate({angle}deg)", class: HAND_CLASS }
                for (index, model) in models.iter().enumerate() {
                    span {
                        key: "{model.id}",
                        style: slot_place_of(index, count),
                        class: "absolute -translate-x-1/2 -translate-y-1/2",
                        span {
                            style: counter_turn.clone(),
                            class: "relative block animate-spin motion-reduce:animate-none",
                            span {
                                "data-active": (index == active_index).to_string(),
                                class: ACTIVE_RING_CLASS,
                            }
                            BrandTile { brand: model.brand, size: BrandTileSize::Xxl }
                        }
                    }
                }
            }
            MeshTile {
                seed: agent_name,
                color: "var(--primary)",
                class: AGENT_CLASS,
            }
            p { class: VIA_CLASS,
                span { class: "text-muted-foreground", "via" }
                WordRoll { text: active.name, labels: names, class: "font-medium" }
            }
        }
    }
}

const MODELS: [SceneModel; 5] = [CLAUDE, CHATGPT, GEMINI, MISTRAL, DEEPSEEK];

/// A planner agent handing its steps round five models.
#[component]
pub fn Illustration01() -> Element {
    rsx! {
        ModelOrbit { agent_name: "Planner", models: &MODELS }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

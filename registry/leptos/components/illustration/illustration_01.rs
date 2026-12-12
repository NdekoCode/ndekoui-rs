use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::parts::geometry::{nearest_angle_of, percent_of, radians_of};
use super::parts::models::{CHATGPT, CLAUDE, DEEPSEEK, GEMINI, MISTRAL, SceneModel};
use super::parts::use_scene_frames::{SceneFrame, use_scene_frames};
use super::parts::use_scene_play::use_scene_play;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::mesh_tile::MeshTile;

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
fn link_after(last: Option<&Link>, active_index: usize, slot_count: usize) -> Link {
    let Some(last) = last else {
        return Link {
            index: 0,
            angle: TOP_OF_ORBIT_DEG,
        };
    };
    let has_handed_over = last.index != active_index;
    if !has_handed_over {
        return *last;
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
    #[prop(default = DEFAULT_HAND_OVER_MS)]
    hand_over_ms: u64,
    /// One turn of the orbit, in seconds.
    #[prop(default = DEFAULT_ORBIT_SECONDS)]
    orbit_seconds: u32,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let play = use_scene_play::<Div>();
    let is_playing = play.is_playing;
    let count = models.len();
    let slot_count = count.max(1);
    let hand_overs = hand_overs_of(count, hand_over_ms);
    let active_index = use_scene_frames(hand_overs, is_playing, play.is_still);
    let link = Memo::new(move |last: Option<&Link>| {
        let active = active_index.get();
        link_after(last, active, slot_count)
    });
    if count == 0 {
        return None;
    }
    let names: Vec<String> = models.iter().map(|model| model.name.to_string()).collect();
    let active_name = Signal::derive(move || {
        let active = active_index.get();
        models[active].name.to_string()
    });
    let label = move || {
        let active = active_index.get();
        label_of(agent_name, models, &models[active])
    };
    let turn = move || turn_style_of(orbit_seconds, is_playing.get(), "normal");
    let counter_turn = move || turn_style_of(orbit_seconds, is_playing.get(), "reverse");
    let hand_style = move || {
        let angle = link.get().angle;
        format!("transform:rotate({angle}deg)")
    };
    let frame_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[FRAME_CLASS, &caller_class])
    };
    let slots = models
        .iter()
        .enumerate()
        .map(|(index, model)| {
            let is_active = move || {
                let active = active_index.get() == index;
                active.to_string()
            };
            view! {
                <span
                    style=slot_place_of(index, count)
                    class="absolute -translate-x-1/2 -translate-y-1/2"
                >
                    <span style=counter_turn class="relative block animate-spin motion-reduce:animate-none">
                        <span data-active=is_active class=ACTIVE_RING_CLASS></span>
                        <BrandTile brand=model.brand size=BrandTileSize::Xxl />
                    </span>
                </span>
            }
        })
        .collect_view();
    let view = view! {
        <div node_ref=play.node_ref role="img" aria-label=label class=frame_class>
            <div style=turn class=ORBIT_CLASS>
                <span style=hand_style class=HAND_CLASS></span>
                {slots}
            </div>
            <MeshTile seed=agent_name color="var(--primary)" class=AGENT_CLASS />
            <p class=VIA_CLASS>
                <span class="text-muted-foreground">via</span>
                <WordRoll text=active_name labels=names class="font-medium" />
            </p>
        </div>
    };
    Some(view)
}

const MODELS: [SceneModel; 5] = [CLAUDE, CHATGPT, GEMINI, MISTRAL, DEEPSEEK];

/// A planner agent handing its steps round five models.
#[component]
pub fn Illustration01() -> impl IntoView {
    view! { <ModelOrbit agent_name="Planner" models=&MODELS /> }
}

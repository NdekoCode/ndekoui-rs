use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::parts::geometry::{ScenePoint, place_of, span_between};
use super::parts::use_scene_animations::use_scene_animations;
use super::parts::use_scene_play::use_scene_play;
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::speech_envelope::noise_at;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::mesh_tile::MeshTile;

/// The agent that hands the work out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PulseLead {
    pub name: &'static str,
    pub series: SeriesSlot,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PulseTool {
    pub id: &'static str,
    pub name: &'static str,
    pub brand: BrandSlug,
}

/// An agent the lead hands work to, and the tools it then calls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PulseAgent {
    pub id: &'static str,
    pub name: &'static str,
    pub series: SeriesSlot,
    pub tool_ids: &'static [&'static str],
}

/// A call from one node to another, and when it leaves in the round.
#[derive(Clone, Debug, PartialEq)]
struct PulseEdge {
    key: String,
    to_key: String,
    from: ScenePoint,
    to: ScenePoint,
    color: &'static str,
    start_ms: f64,
}

/// Every call of the round, and the length of the round.
#[derive(Clone, Debug, PartialEq)]
struct Score {
    edges: Vec<PulseEdge>,
    cycle_ms: f64,
}

const STAGE_ASPECT: f64 = 8.0 / 5.0;

const LEAD_COLUMN: f64 = 0.09;

const AGENT_COLUMN: f64 = 0.46;

const TOOL_COLUMN: f64 = 0.91;

const LEAD_POINT: ScenePoint = ScenePoint {
    x: LEAD_COLUMN,
    y: 0.5,
};

const LEAD_KEY: &str = "lead";

const FIRST_CALL_MS: f64 = 1400.0;

const TRAVEL_MS: f64 = 900.0;

/// An agent calls its first tool once the hand-off from the lead has
/// landed.
const AFTER_HAND_OFF_MS: f64 = TRAVEL_MS + 160.0;

const CALL_GAP_MS: f64 = 760.0;

const REST_MS: f64 = 1300.0;

const TRAVEL_EASE: &str = "cubic-bezier(0.65, 0, 0.35, 1)";

const BUMP_RISE_MS: f64 = 140.0;

const BUMP_FALL_MS: f64 = 420.0;

/// Under reduced motion one streak in three is drawn where it would be in
/// mid flight.
const FROZEN_EVERY: usize = 3;

const NODE_CLASS: &str = "absolute -translate-x-1/2 -translate-y-1/2";

const NAME_CLASS: &str = "text-muted-foreground pointer-events-none absolute top-full left-1/2 mt-1 -translate-x-1/2 text-[11px] leading-4 whitespace-nowrap";

const STREAK_CLASS: &str = "absolute inset-0 opacity-0 data-[frozen=true]:translate-x-[45%] data-[frozen=true]:opacity-100";

fn row_of(index: usize, count: usize) -> f64 {
    let middle = index as f64 + 0.5;
    middle / count as f64
}

fn agent_point_of(index: usize, count: usize) -> ScenePoint {
    ScenePoint {
        x: AGENT_COLUMN,
        y: row_of(index, count),
    }
}

fn tool_point_of(index: usize, count: usize) -> ScenePoint {
    ScenePoint {
        x: TOOL_COLUMN,
        y: row_of(index, count),
    }
}

fn agent_key_of(agent: &PulseAgent) -> String {
    let id = agent.id;
    format!("agent:{id}")
}

fn tool_key_of(tool_id: &str) -> String {
    format!("tool:{tool_id}")
}

/// The wait between two calls changes from call to call, the same way on
/// every round.
fn gap_of(order: usize) -> f64 {
    let noise = noise_at(order as f64, 7.0);
    let stretch = 0.75 + noise * 0.9;
    CALL_GAP_MS * stretch
}

/// When every call leaves: the lead hands work to each agent in turn, and
/// each agent then calls its tools one after the other.
fn score_of(lead: &PulseLead, agents: &[PulseAgent], tools: &[PulseTool]) -> Score {
    let mut edges = Vec::new();
    let mut clock = FIRST_CALL_MS;
    let mut order = 0;
    for (index, agent) in agents.iter().enumerate() {
        let agent_key = agent_key_of(agent);
        let agent_point = agent_point_of(index, agents.len());
        edges.push(PulseEdge {
            key: format!("{LEAD_KEY}>{agent_key}"),
            to_key: agent_key.clone(),
            from: LEAD_POINT,
            to: agent_point,
            color: series_color_of(lead.series),
            start_ms: clock,
        });
        clock += AFTER_HAND_OFF_MS;
        for tool_id in agent.tool_ids {
            let place = tools.iter().position(|tool| tool.id == *tool_id);
            let Some(place) = place else {
                continue;
            };
            let tool_key = tool_key_of(tool_id);
            edges.push(PulseEdge {
                key: format!("{agent_key}>{tool_key}"),
                to_key: tool_key,
                from: agent_point,
                to: tool_point_of(place, tools.len()),
                color: series_color_of(agent.series),
                start_ms: clock,
            });
            clock += gap_of(order);
            order += 1;
        }
    }
    let ends_at = clock + TRAVEL_MS;
    Score {
        edges,
        cycle_ms: ends_at + REST_MS,
    }
}

/// A streak waits hidden at the start of its edge, crosses it once in the
/// round, then waits at the end. Written as JSON keyframes.
fn streak_keyframes_of(edge: &PulseEdge, cycle_ms: f64) -> String {
    let leaves_at = edge.start_ms / cycle_ms;
    let travel = TRAVEL_MS / cycle_ms;
    let shows_at = leaves_at + travel * 0.2;
    let arrives_at = leaves_at + travel;
    let gone_at = arrives_at + travel * 0.15;
    let at_start = "translateX(0%)";
    let at_end = "translateX(100%)";
    let frames = [
        format!(r#"{{"offset":0,"transform":"{at_start}","opacity":0}}"#),
        format!(
            r#"{{"offset":{leaves_at},"transform":"{at_start}","opacity":0,"easing":"{TRAVEL_EASE}"}}"#
        ),
        format!(r#"{{"offset":{shows_at},"opacity":1}}"#),
        format!(r#"{{"offset":{arrives_at},"transform":"{at_end}","opacity":1}}"#),
        format!(r#"{{"offset":{gone_at},"transform":"{at_end}","opacity":0}}"#),
        format!(r#"{{"offset":1,"transform":"{at_end}","opacity":0}}"#),
    ];
    let joined = frames.join(",");
    format!("[{joined}]")
}

fn rest_frame_at(offset: f64) -> String {
    format!(r#"{{"offset":{offset},"transform":"scale(1)"}}"#)
}

/// A node gives a little each time a call lands on it. Written as JSON
/// keyframes.
fn bump_keyframes_of(landings: &[&PulseEdge], cycle_ms: f64) -> String {
    let mut frames = vec![rest_frame_at(0.0)];
    for edge in landings {
        let lands_ms = edge.start_ms + TRAVEL_MS;
        let lands_at = lands_ms / cycle_ms;
        let peak_at = (lands_ms + BUMP_RISE_MS) / cycle_ms;
        let settled_at = (lands_ms + BUMP_FALL_MS) / cycle_ms;
        frames.push(rest_frame_at(lands_at));
        frames.push(format!(
            r#"{{"offset":{peak_at},"transform":"scale(1.1)"}}"#
        ));
        frames.push(rest_frame_at(settled_at));
    }
    frames.push(rest_frame_at(1.0));
    let joined = frames.join(",");
    format!("[{joined}]")
}

fn landings_on<'score>(score: &'score Score, node_key: &str) -> Vec<&'score PulseEdge> {
    score
        .edges
        .iter()
        .filter(|edge| edge.to_key == node_key)
        .collect()
}

fn edge_style_of(edge: &PulseEdge) -> String {
    let span = span_between(edge.from, edge.to, STAGE_ASPECT);
    let place = place_of(edge.from);
    let width = span.length_percent;
    let angle = span.angle_deg;
    format!("{place};width:{width}%;transform:rotate({angle}deg)")
}

fn streak_style_of(edge: &PulseEdge) -> String {
    let color = edge.color;
    format!("background-image:linear-gradient(to right, transparent, {color})")
}

fn is_frozen_streak(is_still: bool, index: usize) -> bool {
    let is_chosen = index.is_multiple_of(FROZEN_EVERY);
    is_still && is_chosen
}

fn structure_key_of(score: &Score) -> String {
    let keys: Vec<&str> = score.edges.iter().map(|edge| edge.key.as_str()).collect();
    keys.join("|")
}

fn label_of(lead: &PulseLead, agents: &[PulseAgent], tools: &[PulseTool]) -> String {
    let agent_names: Vec<&str> = agents.iter().map(|agent| agent.name).collect();
    let tool_names: Vec<&str> = tools.iter().map(|tool| tool.name).collect();
    let crew = agent_names.join(", ");
    let kit = tool_names.join(", ");
    let name = lead.name;
    format!("{name} hands work to {crew}, who call {kit}")
}

/// Plays every streak and every bump of the round, forever: a JavaScript
/// function of the stage.
const ANIMATE_SCORE: &str = r#"(stage) => {
  const timing = { duration: __CYCLE__, iterations: Infinity };
  const streaks = __STREAKS__;
  const bumps = __BUMPS__;
  const animations = [];
  stage.querySelectorAll("[data-pulse-streak]").forEach((runner, index) => {
    const keyframes = streaks[index];
    if (keyframes) {
      animations.push(runner.animate(keyframes, timing));
    }
  });
  stage.querySelectorAll("[data-pulse-node]").forEach((tile) => {
    const keyframes = bumps[tile.dataset.pulseNode];
    if (keyframes) {
      animations.push(tile.animate(keyframes, timing));
    }
  });
  return animations;
}"#;

/// The keyframes of every node a call lands on, as a JSON object by node.
fn bumps_of(score: &Score, node_keys: &[String]) -> String {
    let mut entries = Vec::new();
    for node_key in node_keys {
        let landings = landings_on(score, node_key);
        if landings.is_empty() {
            continue;
        }
        let keyframes = bump_keyframes_of(&landings, score.cycle_ms);
        entries.push(format!("{node_key:?}:{keyframes}"));
    }
    let joined = entries.join(",");
    format!("{{{joined}}}")
}

fn create_of(score: &Score, node_keys: &[String]) -> String {
    let streaks: Vec<String> = score
        .edges
        .iter()
        .map(|edge| streak_keyframes_of(edge, score.cycle_ms))
        .collect();
    let streaks = streaks.join(",");
    let streaks = format!("[{streaks}]");
    let bumps = bumps_of(score, node_keys);
    let cycle = score.cycle_ms.to_string();
    let create = ANIMATE_SCORE.replace("__CYCLE__", &cycle);
    let create = create.replace("__STREAKS__", &streaks);
    create.replace("__BUMPS__", &bumps)
}

fn node_keys_of(agents: &[PulseAgent], tools: &[PulseTool]) -> Vec<String> {
    let mut keys = vec![LEAD_KEY.to_string()];
    keys.extend(agents.iter().map(agent_key_of));
    keys.extend(tools.iter().map(|tool| tool_key_of(tool.id)));
    keys
}

/// A lead agent hands work to its agents, and each agent calls its tools:
/// a streak of light crosses each line as its call leaves, and a node
/// gives a little when a call lands on it. It holds off screen and in a
/// hidden tab; under reduced motion a few streaks rest in mid flight.
#[component]
fn RunPulse(
    lead: PulseLead,
    agents: &'static [PulseAgent],
    tools: &'static [PulseTool],
    #[props(into)] class: Option<String>,
) -> Element {
    let play = use_scene_play();
    let score = use_hook(|| score_of(&lead, agents, tools));
    let create = use_hook(|| {
        let node_keys = node_keys_of(agents, tools);
        create_of(&score, &node_keys)
    });
    let reset_key = structure_key_of(&score);
    use_scene_animations(&play, play.is_playing, &create, &reset_key);
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&["relative aspect-[8/5] w-full max-w-[26rem]", &caller_class]);
    rsx! {
        div {
            role: "img",
            aria_label: label_of(&lead, agents, tools),
            class: root_class,
            "data-ndekoui-scene-play": play.mark(),
            onmounted: move |event| play.on_mounted(event),
            for (index, edge) in score.edges.iter().enumerate() {
                span {
                    key: "{edge.key}",
                    style: edge_style_of(edge),
                    class: "absolute h-0.5 origin-left -translate-y-1/2 overflow-hidden",
                    span { class: "bg-foreground/10 absolute inset-x-0 top-1/2 h-px -translate-y-1/2" }
                    span {
                        "data-pulse-streak": "",
                        "data-frozen": is_frozen_streak(play.is_still, index).to_string(),
                        class: STREAK_CLASS,
                        span {
                            style: streak_style_of(edge),
                            class: "absolute inset-y-0 left-0 w-7 rounded-full",
                        }
                    }
                }
            }
            span { style: place_of(LEAD_POINT), class: NODE_CLASS,
                span { "data-pulse-node": LEAD_KEY, class: "block",
                    MeshTile {
                        seed: lead.name,
                        color: series_color_of(lead.series),
                        class: "block size-10 rounded-[10px]",
                    }
                }
                span { class: NAME_CLASS, "{lead.name}" }
            }
            for (index, agent) in agents.iter().enumerate() {
                span {
                    key: "{agent.id}",
                    style: place_of(agent_point_of(index, agents.len())),
                    class: NODE_CLASS,
                    span {
                        "data-pulse-node": agent_key_of(agent),
                        class: "block",
                        MeshTile {
                            seed: agent.name,
                            color: series_color_of(agent.series),
                            class: "block size-8 rounded-lg",
                        }
                    }
                    span { class: NAME_CLASS, "{agent.name}" }
                }
            }
            for (index, tool) in tools.iter().enumerate() {
                span {
                    key: "{tool.id}",
                    style: place_of(tool_point_of(index, tools.len())),
                    class: NODE_CLASS,
                    span {
                        "data-pulse-node": tool_key_of(tool.id),
                        class: "block",
                        BrandTile {
                            brand: tool.brand,
                            size: BrandTileSize::Lg,
                            class: "flex",
                        }
                    }
                }
            }
        }
    }
}

const LEAD: PulseLead = PulseLead {
    name: "Planner",
    series: SeriesSlot::One,
};

const TOOLS: [PulseTool; 5] = [
    PulseTool {
        id: "notion",
        name: "Notion",
        brand: BrandSlug::Notion,
    },
    PulseTool {
        id: "drive",
        name: "Google Drive",
        brand: BrandSlug::GoogleDrive,
    },
    PulseTool {
        id: "github",
        name: "GitHub",
        brand: BrandSlug::GitHub,
    },
    PulseTool {
        id: "sentry",
        name: "Sentry",
        brand: BrandSlug::Sentry,
    },
    PulseTool {
        id: "linear",
        name: "Linear",
        brand: BrandSlug::Linear,
    },
];

const AGENTS: [PulseAgent; 3] = [
    PulseAgent {
        id: "researcher",
        name: "Researcher",
        series: SeriesSlot::Two,
        tool_ids: &["notion", "drive"],
    },
    PulseAgent {
        id: "coder",
        name: "Coder",
        series: SeriesSlot::Five,
        tool_ids: &["github", "sentry"],
    },
    PulseAgent {
        id: "reviewer",
        name: "Reviewer",
        series: SeriesSlot::Four,
        tool_ids: &["sentry", "linear"],
    },
];

/// A planner handing work to three agents, who call five tools.
#[component]
pub fn Illustration03() -> Element {
    rsx! {
        RunPulse { lead: LEAD, agents: &AGENTS, tools: &TOOLS }
    }
}

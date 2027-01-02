use gpui::{Bounds, Pixels, Role, canvas};
use ndekoui_gpui::frames::use_running_time;
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::speech_envelope::noise_at;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::mesh_tile::MeshTile;

use super::canvas::{length_between, place_along, place_in, stroke_light, stroke_line};
use super::geometry::{ScenePoint, place_of};
use super::use_scene_play::use_scene_play;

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PulseAgent {
    pub id: &'static str,
    pub name: &'static str,
    pub series: SeriesSlot,
    pub tool_ids: &'static [&'static str],
}

#[derive(Clone, Debug, PartialEq)]
struct PulseEdge {
    to_key: String,
    from: ScenePoint,
    to: ScenePoint,
    series: SeriesSlot,
    start_ms: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct Score {
    edges: Vec<PulseEdge>,
    cycle_ms: f64,
}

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

const AFTER_HAND_OFF_MS: f64 = TRAVEL_MS + 160.0;

const CALL_GAP_MS: f64 = 760.0;

const REST_MS: f64 = 1300.0;

const TRAVEL_EASE: Curve = Curve::Bezier(0.65, 0.0, 0.35, 1.0);

/// The shares of a travel the light takes to show and to fade.
const SHOW_SHARE: f64 = 0.2;

const FADE_SHARE: f64 = 0.15;

const STREAK_LENGTH: f32 = 28.0;

const STREAK_WIDTH: f32 = 2.0;

const FROZEN_AT: f32 = 0.45;

const BUMP_RISE_MS: f64 = 140.0;

const BUMP_FALL_MS: f64 = 420.0;

const BUMP_GROWTH: f64 = 0.1;

const FROZEN_EVERY: usize = 3;

fn node_look() -> Look {
    Look::new()
        .absolute()
        .translate(relative(-0.5), relative(-0.5))
}

fn name_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .pointer_events_none()
        .absolute()
        .top_full()
        .left_1_2()
        .mt_1()
        .translate_x(relative(-0.5))
        .text_size(px(11.0))
        .line_height(rems(1.0))
        .whitespace_nowrap()
}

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

fn gap_of(order: usize) -> f64 {
    let noise = noise_at(order as f64, 7.0);
    let stretch = 0.75 + noise * 0.9;
    CALL_GAP_MS * stretch
}

fn score_of(lead: &PulseLead, agents: &[PulseAgent], tools: &[PulseTool]) -> Score {
    let mut edges = Vec::new();
    let mut clock = FIRST_CALL_MS;
    let mut order = 0;
    for (index, agent) in agents.iter().enumerate() {
        let agent_key = agent_key_of(agent);
        let agent_point = agent_point_of(index, agents.len());
        edges.push(PulseEdge {
            to_key: agent_key.clone(),
            from: LEAD_POINT,
            to: agent_point,
            series: lead.series,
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
                to_key: tool_key,
                from: agent_point,
                to: tool_point_of(place, tools.len()),
                series: agent.series,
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

/// Where a light is on its edge, and how bright.
#[derive(Clone, Copy)]
struct Streak {
    travelled: f32,
    opacity: f32,
}

fn streak_at(edge: &PulseEdge, moment_ms: f64) -> Option<Streak> {
    let share = (moment_ms - edge.start_ms) / TRAVEL_MS;
    let is_away = share <= 0.0 || share >= 1.0 + FADE_SHARE;
    if is_away {
        return None;
    }
    let is_fading = share > 1.0;
    if is_fading {
        let faded = (share - 1.0) / FADE_SHARE;
        return Some(Streak {
            travelled: 1.0,
            opacity: 1.0 - faded as f32,
        });
    }
    let shown = (share / SHOW_SHARE).min(1.0);
    Some(Streak {
        travelled: TRAVEL_EASE.ease(share as f32),
        opacity: TRAVEL_EASE.ease(shown as f32),
    })
}

fn bump_after(landed_ms: f64) -> f64 {
    let is_over = landed_ms <= 0.0 || landed_ms >= BUMP_FALL_MS;
    if is_over {
        return 0.0;
    }
    if landed_ms < BUMP_RISE_MS {
        return landed_ms / BUMP_RISE_MS;
    }
    (BUMP_FALL_MS - landed_ms) / (BUMP_FALL_MS - BUMP_RISE_MS)
}

/// A node grows a little each time a light lands on it.
fn node_scale_of(score: &Score, node_key: &str, moment_ms: f64) -> f32 {
    let mut bump: f64 = 0.0;
    for edge in landings_on(score, node_key) {
        let landed_ms = moment_ms - edge.start_ms - TRAVEL_MS;
        bump = bump.max(bump_after(landed_ms));
    }
    let scale = 1.0 + bump * BUMP_GROWTH;
    scale as f32
}

fn landings_on<'score>(score: &'score Score, node_key: &str) -> Vec<&'score PulseEdge> {
    score
        .edges
        .iter()
        .filter(|edge| edge.to_key == node_key)
        .collect()
}

fn is_frozen_streak(is_still: bool, index: usize) -> bool {
    let is_chosen = index.is_multiple_of(FROZEN_EVERY);
    is_still && is_chosen
}

fn shown_streak_of(
    edge: &PulseEdge,
    index: usize,
    moment_ms: f64,
    is_still: bool,
) -> Option<Streak> {
    if is_frozen_streak(is_still, index) {
        return Some(Streak {
            travelled: FROZEN_AT,
            opacity: 1.0,
        });
    }
    streak_at(edge, moment_ms)
}

fn paint_edge(
    edge: &PulseEdge,
    streak: Option<Streak>,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    let from = place_in(bounds, edge.from);
    let to = place_in(bounds, edge.to);
    let track = theme().foreground.opacity(0.1);
    stroke_line(from, to, 1.0, track, window);
    let Some(streak) = streak else {
        return;
    };
    let length = length_between(from, to);
    let tail = length * streak.travelled;
    let head = (tail + STREAK_LENGTH).min(length);
    let color = series_color_of(edge.series).opacity(streak.opacity);
    let tail = place_along(from, to, tail);
    let head = place_along(from, to, head);
    stroke_light(tail, head, STREAK_WIDTH, color, window);
}

fn edges_canvas(score: &Score, moment_ms: f64, is_still: bool) -> impl IntoElement + use<> {
    let edges = score.edges.iter().enumerate();
    let shown: Vec<(PulseEdge, Option<Streak>)> = edges
        .map(|(index, edge)| {
            let streak = shown_streak_of(edge, index, moment_ms, is_still);
            (edge.clone(), streak)
        })
        .collect();
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            for (edge, streak) in &shown {
                paint_edge(edge, *streak, bounds, window);
            }
        },
    )
    .absolute()
    .inset_0()
}

fn label_of(lead: &PulseLead, agents: &[PulseAgent], tools: &[PulseTool]) -> String {
    let agent_names: Vec<&str> = agents.iter().map(|agent| agent.name).collect();
    let tool_names: Vec<&str> = tools.iter().map(|tool| tool.name).collect();
    let crew = agent_names.join(", ");
    let kit = tool_names.join(", ");
    let name = lead.name;
    format!("{name} hands work to {crew}, who call {kit}")
}

pub struct RunPulse {
    key: Key,
    lead: PulseLead,
    agents: &'static [PulseAgent],
    tools: &'static [PulseTool],
    look: Option<Look>,
}

component!(RunPulse);

#[allow(dead_code)]
impl RunPulse {
    #[track_caller]
    pub fn new(
        lead: PulseLead,
        agents: &'static [PulseAgent],
        tools: &'static [PulseTool],
    ) -> Self {
        Self {
            key: Key::here(),
            lead,
            agents,
            tools,
            look: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for RunPulse {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            lead,
            agents,
            tools,
            look,
            ..
        } = self;

        let play = use_scene_play(window, cx);
        let score = use_hook(window, cx, || score_of(&lead, agents, tools));
        let elapsed_ms = use_running_time(window, cx, play.is_playing);
        let moment_ms = elapsed_ms % score.cycle_ms;
        let scale_of = |node_key: &str| {
            let scale = node_scale_of(&score, node_key, moment_ms);
            Look::new().block().scale(scale)
        };
        let caller_look = look.unwrap_or_default();
        let root_look = cn([
            Look::new()
                .relative()
                .aspect_ratio(8.0 / 5.0)
                .w_full()
                .max_w(rems(26.0)),
            caller_look,
        ]);
        div()
            .look(root_look)
            .role(Role::Image)
            .aria_label(label_of(&lead, agents, tools))
            .child(edges_canvas(&score, moment_ms, play.is_still))
            .child(
                div()
                    .look(cn([place_of(LEAD_POINT), node_look()]))
                    .child(
                        div().look(scale_of(LEAD_KEY)).child(
                            MeshTile::new()
                                .look(Look::new().block().size_10().rounded(px(10.0)))
                                .seed(lead.name)
                                .color(series_color_of(lead.series)),
                        ),
                    )
                    .child(div().look(name_look()).child(lead.name)),
            )
            .children(agents.iter().enumerate().map(|(index, agent)| {
                div()
                    .id(agent.id)
                    .look(cn([
                        place_of(agent_point_of(index, agents.len())),
                        node_look(),
                    ]))
                    .child(
                        div().look(scale_of(&agent_key_of(agent))).child(
                            MeshTile::new()
                                .look(Look::new().block().size_8().rounded(theme().radius_lg))
                                .seed(agent.name)
                                .color(series_color_of(agent.series)),
                        ),
                    )
                    .child(div().look(name_look()).child(agent.name))
            }))
            .children(tools.iter().enumerate().map(|(index, tool)| {
                div()
                    .id(tool.id)
                    .look(cn([
                        place_of(tool_point_of(index, tools.len())),
                        node_look(),
                    ]))
                    .child(
                        div().look(scale_of(&tool_key_of(tool.id))).child(
                            BrandTile::new()
                                .look(Look::new().flex())
                                .brand(tool.brand)
                                .size(BrandTileSize::Lg),
                        ),
                    )
            }))
            .child(play.probe())
    }
}

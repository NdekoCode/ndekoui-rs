use gpui::{Empty, Role};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::prefixes_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::mesh_tile::MeshTile;

use super::parts::delay::delay_while;
use super::parts::models::{CHATGPT, CLAUDE, DEEPSEEK, GEMINI, MISTRAL, SceneModel};
use super::parts::prompt_field::PromptField;
use super::parts::typing::key_hold_of;
use super::parts::use_scene_frames::{SceneFrame, use_scene_frames};
use super::parts::use_scene_play::use_scene_play;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TeamTool {
    pub name: &'static str,
    pub brand: BrandSlug,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TeamAgent {
    pub role: &'static str,
    pub series: SeriesSlot,
    pub model: SceneModel,
    pub tools: &'static [TeamTool],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TeamPlay {
    pub prompt: &'static str,
    pub agents: &'static [TeamAgent],
}

#[derive(Clone, Debug, PartialEq)]
struct Beat {
    play_index: usize,
    typed: String,
    is_sending: bool,
    reveal: u8,
}

const REST_MS: u64 = 2800;

const LEAVE_MS: u64 = 260;

const CLEAR_MS: u64 = 620;

const CHARACTER_MS: f64 = 44.0;

const BEFORE_SEND_MS: u64 = 340;

const SEND_MS: u64 = 220;

const BRANCH_MS: u64 = 520;

const CARDS_MS: u64 = 640;

const CARD_STAGGER_MS: u64 = 90;

const TOOLS_AFTER_MODEL_MS: u64 = 140;

const CARD_GAP_REM: f32 = 0.5;

const TYPING_SEED: f64 = 3.0;

const BRANCHED: u8 = 1;

const CARDS: u8 = 2;

const DETAILS: u8 = 3;

fn line_look() -> Look {
    Look::new().bg(theme().foreground.opacity(0.15)).absolute()
}

fn detail_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .items_center()
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .when_data("shown=true", |look| {
            look.opacity(1.0).transition_duration(300)
        })
}

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .min_w_0()
        .translate_y(rems(-0.375))
        .flex_col()
        .gap_1p5()
        .rounded(theme().radius_lg)
        .p_2()
        .opacity(0.0)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::OPACITY | Moves::MOVE, 150, Curve::OutStrong)
        .when_data("shown=true", |look| {
            look.translate_y(px(0.0))
                .opacity(1.0)
                .transition_duration(300)
        })
        .at_container(px(384.0), |look| look.p_2p5())
}

fn trunk_look() -> Look {
    Look::new()
        .top_0()
        .left_1_2()
        .h_3()
        .w_px()
        .origin(0.5, 0.0)
        .scale_y(0.0)
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .when_data("drawn=true", |look| look.scale_y(1.0))
}

fn bar_look() -> Look {
    Look::new()
        .top_3()
        .h_px()
        .scale_x(0.0)
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .when_data("drawn=true", |look| look.scale_x(1.0).transition_delay(150))
}

fn drop_look() -> Look {
    Look::new()
        .top_0()
        .bottom_0()
        .left_1_2()
        .w_px()
        .origin(0.5, 0.0)
        .scale_y(0.0)
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .when_data("drawn=true", |look| look.scale_y(1.0).transition_delay(300))
}

fn rest_of(play_index: usize, prompt: &str) -> Beat {
    Beat {
        play_index,
        typed: prompt.to_string(),
        is_sending: false,
        reveal: DETAILS,
    }
}

fn frame_of(state: Beat, hold_ms: u64) -> SceneFrame<Beat> {
    SceneFrame { state, hold_ms }
}

fn beats_of_play(play_index: usize, prompt: &str) -> Vec<SceneFrame<Beat>> {
    let empty = Beat {
        play_index,
        typed: String::new(),
        is_sending: false,
        reveal: 0,
    };
    let whole = Beat {
        typed: prompt.to_string(),
        ..empty.clone()
    };
    let mut beats = vec![frame_of(empty.clone(), CLEAR_MS)];
    for (index, typed) in prefixes_of(prompt).into_iter().enumerate() {
        let hold_ms = key_hold_of(index, CHARACTER_MS, TYPING_SEED);
        let state = Beat {
            typed,
            ..empty.clone()
        };
        beats.push(frame_of(state, hold_ms));
    }
    beats.push(frame_of(whole.clone(), BEFORE_SEND_MS));
    let sending = Beat {
        is_sending: true,
        ..whole.clone()
    };
    beats.push(frame_of(sending, SEND_MS));
    let branched = Beat {
        reveal: BRANCHED,
        ..whole.clone()
    };
    beats.push(frame_of(branched, BRANCH_MS));
    let carded = Beat {
        reveal: CARDS,
        ..whole
    };
    beats.push(frame_of(carded, CARDS_MS));
    beats.push(frame_of(rest_of(play_index, prompt), REST_MS));
    beats
}

fn beats_of(plays: &[TeamPlay]) -> Vec<SceneFrame<Beat>> {
    let Some(first) = plays.first() else {
        let blank = Beat {
            play_index: 0,
            typed: String::new(),
            is_sending: false,
            reveal: 0,
        };
        return vec![frame_of(blank, REST_MS)];
    };
    let mut leaving = rest_of(0, first.prompt);
    let mut beats = vec![frame_of(leaving.clone(), REST_MS)];
    for offset in 1..=plays.len() {
        let play_index = offset % plays.len();
        let play = plays[play_index];
        let left = Beat {
            reveal: 0,
            ..leaving
        };
        beats.push(frame_of(left, LEAVE_MS));
        beats.extend(beats_of_play(play_index, play.prompt));
        leaving = rest_of(play_index, play.prompt);
    }
    beats.pop();
    beats
}

fn columns_of(count: usize) -> Look {
    Look::new().grid_cols(count as u16)
}

fn label_of(play: &TeamPlay) -> String {
    let roles: Vec<&str> = play.agents.iter().map(|agent| agent.role).collect();
    let team = roles.join(", ");
    let prompt = play.prompt;
    format!("The request \"{prompt}\" becomes a team: {team}")
}

/// From the middle of the first card to the middle of the last one.
fn bar_style_of(count: usize) -> Look {
    let gaps = (count - 1) as f32 * CARD_GAP_REM;
    let halves = (count * 2) as f32;
    let half_column = relative(1.0 / halves);
    let half_gaps = rems(-gaps / halves);
    Look::new()
        .left(half_column)
        .right(half_column)
        .ml(half_gaps)
        .mr(half_gaps)
}

struct Connectors {
    key: Key,
    count: usize,
    is_drawn: bool,
}

component!(Connectors);

impl Connectors {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            count: 0,
            is_drawn: false,
        }
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn is_drawn(mut self, is_drawn: bool) -> Self {
        self.is_drawn = is_drawn;
        self
    }
}

impl RenderOnce for Connectors {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            count, is_drawn, ..
        } = self;

        let drawn = is_drawn.to_string();
        div()
            .look(Look::new().relative().h_7())
            .child(
                div()
                    .look(cn([line_look(), trunk_look()]))
                    .data(format!("drawn={drawn}"), true),
            )
            .child(
                div()
                    .look(cn([bar_style_of(count), cn([line_look(), bar_look()])]))
                    .data(format!("drawn={drawn}"), true),
            )
            .child(
                div()
                    .look(cn([
                        columns_of(count),
                        Look::new()
                            .absolute()
                            .left_0()
                            .right_0()
                            .top_3()
                            .grid()
                            .h_4()
                            .gap_2(),
                    ]))
                    .children((0..count).map(|drop| {
                        div().id(drop).look(Look::new().relative()).child(
                            div()
                                .look(cn([line_look(), drop_look()]))
                                .data(format!("drawn={drawn}"), true),
                        )
                    })),
            )
    }
}

struct AgentCard {
    key: Key,
    agent: TeamAgent,
    order: usize,
    reveal: u8,
}

component!(AgentCard);

impl AgentCard {
    #[track_caller]
    pub fn new(agent: TeamAgent) -> Self {
        Self {
            key: Key::here(),
            agent,
            order: 0,
            reveal: 0,
        }
    }

    pub fn order(mut self, order: usize) -> Self {
        self.order = order;
        self
    }

    pub fn reveal(mut self, reveal: u8) -> Self {
        self.reveal = reveal;
        self
    }
}

impl RenderOnce for AgentCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            agent,
            order,
            reveal,
            ..
        } = self;

        let is_shown = reveal >= CARDS;
        let has_details = reveal >= DETAILS;
        let card_delay_ms = order as u64 * CARD_STAGGER_MS;
        let tools_delay_ms = card_delay_ms + TOOLS_AFTER_MODEL_MS;
        let color = series_color_of(agent.series);
        div()
            .look(cn([delay_while(is_shown, card_delay_ms), card_look()]))
            .data("shown", is_shown)
            .data("shown=false", !is_shown)
            .data("shown=true", is_shown)
            .child(
                MeshTile::new()
                    .look(Look::new().block())
                    .seed(agent.role)
                    .color(color),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .truncate()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(agent.role),
            )
            .child(
                div()
                    .look(cn([
                        delay_while(has_details, card_delay_ms),
                        cn([detail_look(), Look::new().gap_1p5()]),
                    ]))
                    .data("shown", has_details)
                    .data("shown=false", !has_details)
                    .data("shown=true", has_details)
                    .child(
                        BrandTile::new()
                            .brand(agent.model.brand)
                            .size(BrandTileSize::Sm),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_size(px(11.0))
                                    .line_height(rems(1.0)),
                            )
                            .child(agent.model.name),
                    ),
            )
            .child(
                div()
                    .look(cn([
                        delay_while(has_details, tools_delay_ms),
                        cn([detail_look(), Look::new().gap_1()]),
                    ]))
                    .data("shown", has_details)
                    .data("shown=false", !has_details)
                    .data("shown=true", has_details)
                    .children(
                        agent
                            .tools
                            .iter()
                            .map(|tool| BrandTile::new().key(tool.name).brand(tool.brand)),
                    ),
            )
    }
}

struct PromptToTeam {
    key: Key,
    plays: &'static [TeamPlay],
    look: Option<Look>,
}

component!(PromptToTeam);

impl PromptToTeam {
    #[track_caller]
    pub fn new(plays: &'static [TeamPlay]) -> Self {
        Self {
            key: Key::here(),
            plays,
            look: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for PromptToTeam {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { plays, look, .. } = self;

        let play = use_scene_play(window, cx);
        let beats = use_hook(window, cx, || beats_of(plays));
        let beat = use_scene_frames(window, cx, &beats, play.is_playing, play.is_still);
        let Some(shown) = plays.get(beat.play_index) else {
            return Empty.into_any_element();
        };
        let count = shown.agents.len().max(1);
        let is_typing = beat.reveal == 0;
        let is_branched = beat.reveal >= BRANCHED;
        let caller_look = look.unwrap_or_default();
        let root_look = cn([
            Look::new()
                .container()
                .flex()
                .w_full()
                .max_w(rems(26.0))
                .flex_col(),
            caller_look,
        ]);
        div()
            .look(root_look)
            .role(Role::Image)
            .aria_label(label_of(shown))
            .child(
                PromptField::new()
                    .typed(beat.typed.clone())
                    .is_sending(beat.is_sending)
                    .is_typing(is_typing),
            )
            .child(Connectors::new().count(count).is_drawn(is_branched))
            .child(
                div()
                    .look(cn([columns_of(count), Look::new().grid().gap_2()]))
                    .children(shown.agents.iter().enumerate().map(|(index, agent)| {
                        AgentCard::new(*agent)
                            .key(format!("seat-{index}"))
                            .order(index)
                            .reveal(beat.reveal)
                    })),
            )
            .child(play.probe())
            .into_any_element()
    }
}

const RESEARCH_TOOLS: [TeamTool; 2] = [
    TeamTool {
        name: "Notion",
        brand: BrandSlug::Notion,
    },
    TeamTool {
        name: "Google Drive",
        brand: BrandSlug::GoogleDrive,
    },
];

const ANALYSIS_TOOLS: [TeamTool; 2] = [
    TeamTool {
        name: "PostgreSQL",
        brand: BrandSlug::PostgreSql,
    },
    TeamTool {
        name: "Stripe",
        brand: BrandSlug::Stripe,
    },
];

const WRITING_TOOLS: [TeamTool; 2] = [
    TeamTool {
        name: "Google Docs",
        brand: BrandSlug::GoogleDocs,
    },
    TeamTool {
        name: "Gmail",
        brand: BrandSlug::Gmail,
    },
];

const PLANNING_TOOLS: [TeamTool; 2] = [
    TeamTool {
        name: "Linear",
        brand: BrandSlug::Linear,
    },
    TeamTool {
        name: "Sentry",
        brand: BrandSlug::Sentry,
    },
];

const CODING_TOOLS: [TeamTool; 2] = [
    TeamTool {
        name: "GitHub",
        brand: BrandSlug::GitHub,
    },
    TeamTool {
        name: "Vercel",
        brand: BrandSlug::Vercel,
    },
];

const REVIEW_TOOLS: [TeamTool; 2] = [
    TeamTool {
        name: "GitHub",
        brand: BrandSlug::GitHub,
    },
    TeamTool {
        name: "Linear",
        brand: BrandSlug::Linear,
    },
];

const SIGNUP_TEAM: [TeamAgent; 3] = [
    TeamAgent {
        role: "Researcher",
        series: SeriesSlot::Two,
        model: CLAUDE,
        tools: &RESEARCH_TOOLS,
    },
    TeamAgent {
        role: "Analyst",
        series: SeriesSlot::Three,
        model: GEMINI,
        tools: &ANALYSIS_TOOLS,
    },
    TeamAgent {
        role: "Writer",
        series: SeriesSlot::Four,
        model: CHATGPT,
        tools: &WRITING_TOOLS,
    },
];

const CHECKOUT_TEAM: [TeamAgent; 3] = [
    TeamAgent {
        role: "Planner",
        series: SeriesSlot::One,
        model: MISTRAL,
        tools: &PLANNING_TOOLS,
    },
    TeamAgent {
        role: "Coder",
        series: SeriesSlot::Five,
        model: CLAUDE,
        tools: &CODING_TOOLS,
    },
    TeamAgent {
        role: "Reviewer",
        series: SeriesSlot::Four,
        model: DEEPSEEK,
        tools: &REVIEW_TOOLS,
    },
];

const PLAYS: [TeamPlay; 2] = [
    TeamPlay {
        prompt: "Find why signups dropped last week",
        agents: &SIGNUP_TEAM,
    },
    TeamPlay {
        prompt: "Fix the failing checkout tests",
        agents: &CHECKOUT_TEAM,
    },
];

pub struct Illustration04 {
    key: Key,
}

component!(Illustration04);
ndekoui_gpui::default_new!(Illustration04);

#[allow(dead_code)]
impl Illustration04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Illustration04 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        PromptToTeam::new(&PLAYS)
    }
}

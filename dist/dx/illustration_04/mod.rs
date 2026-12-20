use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use self::parts::delay::delay_while;
use self::parts::models::{CHATGPT, CLAUDE, DEEPSEEK, GEMINI, MISTRAL, SceneModel};
use self::parts::prompt_field::PromptField;
use self::parts::typing::key_hold_of;
use self::parts::use_scene_frames::{SceneFrame, use_scene_frames};
use self::parts::use_scene_play::use_scene_play;
use crate::components::agent_run::{SeriesSlot, series_color_of};
use crate::components::brand_logos::BrandSlug;
use crate::components::demonstration::prefixes_of;
use crate::components::brand_tile::{BrandTile, BrandTileSize};
use crate::components::mesh_tile::MeshTile;

/// A tool an agent of the team reaches for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TeamTool {
    pub name: &'static str,
    pub brand: BrandSlug,
}

/// An agent of the team: its role, its colour, its model and its tools.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TeamAgent {
    pub role: &'static str,
    pub series: SeriesSlot,
    pub model: SceneModel,
    pub tools: &'static [TeamTool],
}

/// A request the scene types, and the team it becomes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TeamPlay {
    pub prompt: &'static str,
    pub agents: &'static [TeamAgent],
}

/// One frame of the scene. `reveal` says how much of the team shows:
/// nothing, the connectors, the cards with their roles, then their models
/// and tools.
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

const CARD_GAP_REM: f64 = 0.5;

const TYPING_SEED: f64 = 3.0;

const BRANCHED: u8 = 1;

const CARDS: u8 = 2;

const DETAILS: u8 = 3;

const LINE: &str = "bg-foreground/15 absolute";

const DETAIL: &str = "flex min-w-0 items-center opacity-0 transition-opacity duration-150 data-[shown=true]:opacity-100 data-[shown=true]:duration-300";

const CARD_CLASS: &str = "bg-card hairline-ring ring-border flex min-w-0 -translate-y-1.5 flex-col gap-1.5 rounded-lg p-2 opacity-0 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[opacity,translate] duration-150 ease-(--ease-out-strong) data-[shown=true]:translate-y-0 data-[shown=true]:opacity-100 data-[shown=true]:duration-300 @sm:p-2.5";

const TRUNK_CLASS: &str = "top-0 left-1/2 h-3 w-px origin-top scale-y-0 transition-transform duration-200 ease-(--ease-out-strong) data-[drawn=true]:scale-y-100";

const BAR_CLASS: &str = "top-3 h-px scale-x-0 transition-transform duration-300 ease-(--ease-out-strong) data-[drawn=true]:scale-x-100 data-[drawn=true]:delay-150";

const DROP_CLASS: &str = "inset-y-0 left-1/2 w-px origin-top scale-y-0 transition-transform duration-200 ease-(--ease-out-strong) data-[drawn=true]:scale-y-100 data-[drawn=true]:delay-300";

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

/// The book opens on the first team at rest. Every play is then typed,
/// sent and branched in turn, and the round ends on the beats that bring
/// the first play back, so the loop closes on its first frame. Before a
/// play, the team on stage leaves: the cards fade out while they still
/// hold their own content.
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

fn columns_of(count: usize) -> String {
    format!("grid-template-columns:repeat({count}, minmax(0, 1fr))")
}

fn label_of(play: &TeamPlay) -> String {
    let roles: Vec<&str> = play.agents.iter().map(|agent| agent.role).collect();
    let team = roles.join(", ");
    let prompt = play.prompt;
    format!("The request \"{prompt}\" becomes a team: {team}")
}

fn bar_style_of(count: usize) -> String {
    let gaps = (count - 1) as f64 * CARD_GAP_REM;
    let halves = count * 2;
    let half_column = format!("calc((100% - {gaps}rem) / {halves})");
    format!("left:{half_column};right:{half_column}")
}

#[component]
fn Connectors(count: usize, is_drawn: bool) -> Element {
    let drawn = is_drawn.to_string();
    rsx! {
        div { class: "relative h-7",
            span { "data-drawn": "{drawn}", class: cn(&[LINE, TRUNK_CLASS]) }
            span {
                "data-drawn": "{drawn}",
                style: bar_style_of(count),
                class: cn(&[LINE, BAR_CLASS]),
            }
            div {
                style: columns_of(count),
                class: "absolute inset-x-0 top-3 grid h-4 gap-2",
                for drop in 0..count {
                    span { key: "{drop}", class: "relative",
                        span {
                            "data-drawn": "{drawn}",
                            class: cn(&[LINE, DROP_CLASS]),
                        }
                    }
                }
            }
        }
    }
}

/// A card is a seat, not an agent: it stays mounted when the team
/// changes, so it can fade out and in with its new content.
#[component]
fn AgentCard(agent: TeamAgent, order: usize, reveal: u8) -> Element {
    let is_shown = reveal >= CARDS;
    let has_details = reveal >= DETAILS;
    let card_delay_ms = order as u64 * CARD_STAGGER_MS;
    let tools_delay_ms = card_delay_ms + TOOLS_AFTER_MODEL_MS;
    let color = series_color_of(agent.series);
    rsx! {
        div {
            "data-shown": is_shown.to_string(),
            style: delay_while(is_shown, card_delay_ms),
            class: CARD_CLASS,
            MeshTile { seed: agent.role, color, class: "block" }
            p { class: "truncate text-xs leading-4 font-medium", "{agent.role}" }
            p {
                "data-shown": has_details.to_string(),
                style: delay_while(has_details, card_delay_ms),
                class: cn(&[DETAIL, "gap-1.5"]),
                BrandTile { brand: agent.model.brand, size: BrandTileSize::Sm }
                span { class: "text-muted-foreground truncate text-[11px] leading-4",
                    "{agent.model.name}"
                }
            }
            p {
                "data-shown": has_details.to_string(),
                style: delay_while(has_details, tools_delay_ms),
                class: cn(&[DETAIL, "gap-1"]),
                for tool in agent.tools {
                    BrandTile { key: "{tool.name}", brand: tool.brand }
                }
            }
        }
    }
}

/// A request typed into a prompt field branches into a team of agents,
/// each card with its role, then its model and tools. The scene types
/// each request in turn; it holds off screen and in a hidden tab, and
/// rests on the first team under reduced motion.
#[component]
fn PromptToTeam(plays: &'static [TeamPlay], #[props(into)] class: Option<String>) -> Element {
    let play = use_scene_play();
    let beats = use_hook(|| beats_of(plays));
    let beat = use_scene_frames(&beats, play.is_playing, play.is_still);
    let Some(shown) = plays.get(beat.play_index) else {
        return rsx! {};
    };
    let count = shown.agents.len().max(1);
    let is_typing = beat.reveal == 0;
    let is_branched = beat.reveal >= BRANCHED;
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&[
        "@container flex w-full max-w-[26rem] flex-col",
        &caller_class,
    ]);
    rsx! {
        div {
            role: "img",
            aria_label: label_of(shown),
            class: root_class,
            "data-ndekoui-scene-play": play.mark(),
            onmounted: move |event| play.on_mounted(event),
            PromptField {
                typed: beat.typed.clone(),
                is_sending: beat.is_sending,
                is_typing,
            }
            Connectors { count, is_drawn: is_branched }
            div { style: columns_of(count), class: "grid gap-2",
                for (index, agent) in shown.agents.iter().enumerate() {
                    AgentCard {
                        key: "seat-{index}",
                        agent: *agent,
                        order: index,
                        reveal: beat.reveal,
                    }
                }
            }
        }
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

/// Two requests typed in turn, each branching into its team of agents.
#[component]
pub fn Illustration04() -> Element {
    rsx! {
        PromptToTeam { plays: &PLAYS }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

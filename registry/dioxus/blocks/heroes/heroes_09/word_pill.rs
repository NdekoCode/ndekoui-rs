use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::series_color_of;

use super::data::{AGENTS, Agent, AgentId, Change};

fn agent_of(id: AgentId) -> &'static Agent {
    let found = AGENTS.iter().find(|agent| agent.id == id);
    found.unwrap_or(&AGENTS[0])
}

fn chip_style_of(id: AgentId) -> String {
    let agent = agent_of(id);
    let style = format!("--chip:{}", series_color_of(agent.series));
    style
}

fn wipe_class_of(has_changed: bool) -> Option<&'static str> {
    if has_changed {
        return Some("starting:scale-x-0");
    }
    None
}

const LAYER: &str = "chip-3d absolute inset-0 -z-10 rounded-[inherit]";

const WIPE_LAYER: &str = "origin-left transition-transform duration-500 ease-(--ease-out-strong) motion-reduce:transition-none";

#[component]
pub fn WordPill(change: Change) -> Element {
    let agent = agent_of(change.to);
    let has_changed = change.id > 0;
    let style = chip_style_of(change.from);
    let style_2 = chip_style_of(change.to);
    let class = cn(&[
        LAYER,
        WIPE_LAYER,
        wipe_class_of(has_changed).unwrap_or_default(),
    ]);
    rsx! {
        span { class: "relative isolate inline-flex overflow-hidden rounded-2xl px-3 py-0.5 @2xl:px-4",
            span {
                key: "from-{change.id}",
                aria_hidden: "true",
                style,
                class: LAYER,
            }
            span {
                key: "to-{change.id}",
                aria_hidden: "true",
                style: style_2,
                class,
            }
            WordRoll { text: "{agent.role}" }
        }
    }
}

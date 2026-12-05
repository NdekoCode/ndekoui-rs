use leptos::prelude::*;
use ndekoui_leptos::cn;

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
pub fn WordPill(change: Signal<Change>) -> impl IntoView {
    let agent = move || agent_of(change.get().to);
    let has_changed = move || change.get().id > 0;
    let text = Signal::derive(move || agent().role.to_string());
    view! {
        <span
            class="relative isolate inline-flex overflow-hidden rounded-2xl px-3 py-0.5 @2xl:px-4"
        >
            <span aria-hidden="true" style=move || chip_style_of(change.get().from) class=LAYER />
            <span
                aria-hidden="true"
                style=move || chip_style_of(change.get().to)
                class=move || cn(&[LAYER, WIPE_LAYER, wipe_class_of(has_changed()).unwrap_or_default()])
            />
            <WordRoll text=text />
        </span>
    }
}

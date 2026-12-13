//! The components of the `agent` category, read from the registry itself, so
//! the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/dioxus/components/agent/agent_01.rs"]
pub mod agent_01;
#[path = "../../../../../registry/dioxus/components/agent/agent_02.rs"]
pub mod agent_02;
#[path = "../../../../../registry/dioxus/components/agent/agent_03.rs"]
pub mod agent_03;
#[path = "../../../../../registry/dioxus/components/agent/agent_04.rs"]
pub mod agent_04;
#[path = "../../../../../registry/dioxus/components/agent/agent_05.rs"]
pub mod agent_05;
#[path = "../../../../../registry/dioxus/components/agent/agent_06.rs"]
pub mod agent_06;
#[path = "../../../../../registry/dioxus/components/agent/agent_07.rs"]
pub mod agent_07;
#[path = "../../../../../registry/dioxus/components/agent/agent_08.rs"]
pub mod agent_08;
#[path = "../../../../../registry/dioxus/components/agent/agent_09.rs"]
pub mod agent_09;
#[path = "../../../../../registry/dioxus/components/agent/agent_10.rs"]
pub mod agent_10;
#[path = "../../../../../registry/dioxus/components/agent/agent_11.rs"]
pub mod agent_11;
#[path = "../../../../../registry/dioxus/components/agent/agent_12.rs"]
pub mod agent_12;
#[path = "../../../../../registry/dioxus/components/agent/agent_13.rs"]
pub mod agent_13;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/dioxus/components/agent/parts"]
pub mod parts {
    #[path = "agent_actions.rs"]
    pub mod agent_actions;
    #[path = "agent_clock.rs"]
    pub mod agent_clock;
    #[path = "agent_status.rs"]
    pub mod agent_status;
    #[path = "agent_tile.rs"]
    pub mod agent_tile;
    #[path = "cost_figure.rs"]
    pub mod cost_figure;
    #[path = "crew.rs"]
    pub mod crew;
    #[path = "demo.rs"]
    pub mod demo;
    #[path = "focus_later.rs"]
    pub mod focus_later;
    #[path = "keyed_height.rs"]
    pub mod keyed_height;
    #[path = "relative_time.rs"]
    pub mod relative_time;
    #[path = "tool_tile.rs"]
    pub mod tool_tile;
    #[path = "use_agent_announcement.rs"]
    pub mod use_agent_announcement;
    #[path = "use_open_state.rs"]
    pub mod use_open_state;
}

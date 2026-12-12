//! The components of the `agent` category, read from the registry itself, so
//! the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/dioxus/components/agent/agent_04.rs"]
pub mod agent_04;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/dioxus/components/agent/parts"]
pub mod parts {
    #[path = "agent_tile.rs"]
    pub mod agent_tile;
    #[path = "crew.rs"]
    pub mod crew;
}

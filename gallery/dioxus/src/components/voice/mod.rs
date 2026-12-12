//! The components of the `voice` category, read from the registry itself, so
//! the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/dioxus/components/voice/voice_01.rs"]
pub mod voice_01;
#[path = "../../../../../registry/dioxus/components/voice/voice_02.rs"]
pub mod voice_02;
#[path = "../../../../../registry/dioxus/components/voice/voice_03.rs"]
pub mod voice_03;
#[path = "../../../../../registry/dioxus/components/voice/voice_04.rs"]
pub mod voice_04;
#[path = "../../../../../registry/dioxus/components/voice/voice_05.rs"]
pub mod voice_05;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/dioxus/components/voice/parts"]
pub mod parts {
    #[path = "canvas.rs"]
    pub mod canvas;
    #[path = "level.rs"]
    pub mod level;
    #[path = "particle_field.rs"]
    pub mod particle_field;
    #[path = "ring_geometry.rs"]
    pub mod ring_geometry;
    #[path = "ring_loops.rs"]
    pub mod ring_loops;
    #[path = "ring_pace.rs"]
    pub mod ring_pace;
    #[path = "use_play_while_seen.rs"]
    pub mod use_play_while_seen;
    #[path = "use_ring_motion.rs"]
    pub mod use_ring_motion;
    #[path = "voice_state.rs"]
    pub mod voice_state;
}

//! The components of the `illustration` category, read from the registry
//! itself, so the gallery shows the very code that `cargo ndekoui add` copies
//! into a project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/dioxus/components/illustration/illustration_01.rs"]
pub mod illustration_01;
#[path = "../../../../../registry/dioxus/components/illustration/illustration_03.rs"]
pub mod illustration_03;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/dioxus/components/illustration/parts"]
pub mod parts {
    #[path = "geometry.rs"]
    pub mod geometry;
    #[path = "models.rs"]
    pub mod models;
    #[path = "use_scene_animations.rs"]
    pub mod use_scene_animations;
    #[path = "use_scene_frames.rs"]
    pub mod use_scene_frames;
    #[path = "use_scene_play.rs"]
    pub mod use_scene_play;
}

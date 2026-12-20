//! The components of the `illustration` category, read from the registry
//! itself, so the gallery shows the very code that `cargo ndekoui add` copies
//! into a project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/dioxus/components/illustration/illustration_01.rs"]
pub mod illustration_01;
#[path = "../../../../../registry/dioxus/components/illustration/illustration_02.rs"]
pub mod illustration_02;
#[path = "../../../../../registry/dioxus/components/illustration/illustration_03.rs"]
pub mod illustration_03;
#[path = "../../../../../registry/dioxus/components/illustration/illustration_04.rs"]
pub mod illustration_04;
#[path = "../../../../../registry/dioxus/components/illustration/illustration_05.rs"]
pub mod illustration_05;
#[path = "../../../../../registry/dioxus/components/illustration/illustration_06.rs"]
pub mod illustration_06;
#[path = "../../../../../registry/dioxus/components/illustration/illustration_07.rs"]
pub mod illustration_07;
#[path = "../../../../../registry/dioxus/components/illustration/illustration_08.rs"]
pub mod illustration_08;
#[path = "../../../../../registry/dioxus/components/illustration/illustration_09.rs"]
pub mod illustration_09;
#[path = "../../../../../registry/dioxus/components/illustration/illustration_10.rs"]
pub mod illustration_10;
#[path = "../../../../../registry/dioxus/components/illustration/illustration_11.rs"]
pub mod illustration_11;
#[path = "../../../../../registry/dioxus/components/illustration/illustration_12.rs"]
pub mod illustration_12;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/dioxus/components/illustration/parts"]
pub mod parts {
    #[path = "canvas.rs"]
    pub mod canvas;
    #[path = "delay.rs"]
    pub mod delay;
    #[path = "geometry.rs"]
    pub mod geometry;
    #[path = "models.rs"]
    pub mod models;
    #[path = "prompt_field.rs"]
    pub mod prompt_field;
    #[path = "run_pulse.rs"]
    pub mod run_pulse;
    #[path = "typing.rs"]
    pub mod typing;
    #[path = "use_scene_animations.rs"]
    pub mod use_scene_animations;
    #[path = "use_scene_frames.rs"]
    pub mod use_scene_frames;
    #[path = "use_scene_play.rs"]
    pub mod use_scene_play;
}

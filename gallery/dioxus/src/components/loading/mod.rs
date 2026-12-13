//! The components of the `loading` category, read from the registry itself, so
//! the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/dioxus/components/loading/loading_01.rs"]
pub mod loading_01;
#[path = "../../../../../registry/dioxus/components/loading/loading_02.rs"]
pub mod loading_02;
#[path = "../../../../../registry/dioxus/components/loading/loading_03.rs"]
pub mod loading_03;
#[path = "../../../../../registry/dioxus/components/loading/loading_04.rs"]
pub mod loading_04;
#[path = "../../../../../registry/dioxus/components/loading/loading_05.rs"]
pub mod loading_05;
#[path = "../../../../../registry/dioxus/components/loading/loading_06.rs"]
pub mod loading_06;
#[path = "../../../../../registry/dioxus/components/loading/loading_07.rs"]
pub mod loading_07;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/dioxus/components/loading/parts"]
pub mod parts {
    #[path = "done_mark.rs"]
    pub mod done_mark;
    #[path = "loops.rs"]
    pub mod loops;
    #[path = "shimmer_label.rs"]
    pub mod shimmer_label;
    #[path = "sweep.rs"]
    pub mod sweep;
    #[path = "thinking_demo.rs"]
    pub mod thinking_demo;
    #[path = "thinking_status.rs"]
    pub mod thinking_status;
    #[path = "use_loops.rs"]
    pub mod use_loops;
}

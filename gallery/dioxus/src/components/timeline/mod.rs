//! The components of the `timeline` category, read from the registry itself, so
//! the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/dioxus/components/timeline/timeline_01.rs"]
pub mod timeline_01;
#[path = "../../../../../registry/dioxus/components/timeline/timeline_02.rs"]
pub mod timeline_02;
#[path = "../../../../../registry/dioxus/components/timeline/timeline_03.rs"]
pub mod timeline_03;
#[path = "../../../../../registry/dioxus/components/timeline/timeline_04.rs"]
pub mod timeline_04;
#[path = "../../../../../registry/dioxus/components/timeline/timeline_05.rs"]
pub mod timeline_05;
#[path = "../../../../../registry/dioxus/components/timeline/timeline_06.rs"]
pub mod timeline_06;
#[path = "../../../../../registry/dioxus/components/timeline/timeline_07.rs"]
pub mod timeline_07;
#[path = "../../../../../registry/dioxus/components/timeline/timeline_08.rs"]
pub mod timeline_08;
#[path = "../../../../../registry/dioxus/components/timeline/timeline_09.rs"]
pub mod timeline_09;
#[path = "../../../../../registry/dioxus/components/timeline/timeline_10.rs"]
pub mod timeline_10;
#[path = "../../../../../registry/dioxus/components/timeline/timeline_11.rs"]
pub mod timeline_11;
#[path = "../../../../../registry/dioxus/components/timeline/timeline_12.rs"]
pub mod timeline_12;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/dioxus/components/timeline/parts"]
pub mod parts {
    #[path = "ago_time.rs"]
    pub mod ago_time;
    #[path = "by_width.rs"]
    pub mod by_width;
    #[path = "dates.rs"]
    pub mod dates;
    #[path = "markers.rs"]
    pub mod markers;
    #[path = "step_state.rs"]
    pub mod step_state;
}

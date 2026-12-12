//! The components of the `activity` category, read from the registry itself, so
//! the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/dioxus/components/activity/activity_01.rs"]
pub mod activity_01;
#[path = "../../../../../registry/dioxus/components/activity/activity_02.rs"]
pub mod activity_02;
#[path = "../../../../../registry/dioxus/components/activity/activity_03.rs"]
pub mod activity_03;
#[path = "../../../../../registry/dioxus/components/activity/activity_04.rs"]
pub mod activity_04;
#[path = "../../../../../registry/dioxus/components/activity/activity_05.rs"]
pub mod activity_05;
#[path = "../../../../../registry/dioxus/components/activity/activity_06.rs"]
pub mod activity_06;
#[path = "../../../../../registry/dioxus/components/activity/activity_07.rs"]
pub mod activity_07;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/dioxus/components/activity/parts"]
pub mod parts {
    #[path = "activity_model.rs"]
    pub mod activity_model;
    #[path = "event_parts.rs"]
    pub mod event_parts;
    #[path = "glyphs.rs"]
    pub mod glyphs;
    #[path = "motion_parts.rs"]
    pub mod motion_parts;
    #[path = "people.rs"]
    pub mod people;
    #[path = "time.rs"]
    pub mod time;
}

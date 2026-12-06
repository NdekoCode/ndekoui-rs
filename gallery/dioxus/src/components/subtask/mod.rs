//! The components of the `subtask` category, read from the registry itself, so
//! the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/dioxus/components/subtask/subtask_01.rs"]
pub mod subtask_01;
#[path = "../../../../../registry/dioxus/components/subtask/subtask_02.rs"]
pub mod subtask_02;
#[path = "../../../../../registry/dioxus/components/subtask/subtask_03.rs"]
pub mod subtask_03;
#[path = "../../../../../registry/dioxus/components/subtask/subtask_04.rs"]
pub mod subtask_04;
#[path = "../../../../../registry/dioxus/components/subtask/subtask_05.rs"]
pub mod subtask_05;
#[path = "../../../../../registry/dioxus/components/subtask/subtask_06.rs"]
pub mod subtask_06;
#[path = "../../../../../registry/dioxus/components/subtask/subtask_07.rs"]
pub mod subtask_07;
#[path = "../../../../../registry/dioxus/components/subtask/subtask_08.rs"]
pub mod subtask_08;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/dioxus/components/subtask/parts"]
pub mod parts {
    #[path = "motion_parts.rs"]
    pub mod motion_parts;
    #[path = "people.rs"]
    pub mod people;
    #[path = "subtask_data.rs"]
    pub mod subtask_data;
    #[path = "subtask_parts.rs"]
    pub mod subtask_parts;
}

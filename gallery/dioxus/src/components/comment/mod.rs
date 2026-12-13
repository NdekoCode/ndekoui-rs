//! The components of the `comment` category, read from the registry itself, so
//! the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/dioxus/components/comment/comment_01.rs"]
pub mod comment_01;
#[path = "../../../../../registry/dioxus/components/comment/comment_02.rs"]
pub mod comment_02;
#[path = "../../../../../registry/dioxus/components/comment/comment_03.rs"]
pub mod comment_03;
#[path = "../../../../../registry/dioxus/components/comment/comment_04.rs"]
pub mod comment_04;
#[path = "../../../../../registry/dioxus/components/comment/comment_05.rs"]
pub mod comment_05;
#[path = "../../../../../registry/dioxus/components/comment/comment_06.rs"]
pub mod comment_06;
#[path = "../../../../../registry/dioxus/components/comment/comment_07.rs"]
pub mod comment_07;
#[path = "../../../../../registry/dioxus/components/comment/comment_08.rs"]
pub mod comment_08;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/dioxus/components/comment/parts"]
pub mod parts {
    #[path = "comment_field.rs"]
    pub mod comment_field;
    #[path = "comment_model.rs"]
    pub mod comment_model;
    #[path = "comment_parts.rs"]
    pub mod comment_parts;
    #[path = "motion_parts.rs"]
    pub mod motion_parts;
    #[path = "people.rs"]
    pub mod people;
    #[path = "time.rs"]
    pub mod time;
}

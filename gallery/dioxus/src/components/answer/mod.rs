//! The components of the `answer` category, read from the registry itself, so
//! the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/dioxus/components/answer/answer_01.rs"]
pub mod answer_01;
#[path = "../../../../../registry/dioxus/components/answer/answer_02.rs"]
pub mod answer_02;
#[path = "../../../../../registry/dioxus/components/answer/answer_03.rs"]
pub mod answer_03;
#[path = "../../../../../registry/dioxus/components/answer/answer_04.rs"]
pub mod answer_04;
#[path = "../../../../../registry/dioxus/components/answer/answer_05.rs"]
pub mod answer_05;
#[path = "../../../../../registry/dioxus/components/answer/answer_06.rs"]
pub mod answer_06;
#[path = "../../../../../registry/dioxus/components/answer/answer_07.rs"]
pub mod answer_07;
#[path = "../../../../../registry/dioxus/components/answer/answer_08.rs"]
pub mod answer_08;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/dioxus/components/answer/parts"]
pub mod parts {
    #[path = "copy_action.rs"]
    pub mod copy_action;
    #[path = "copy_label_button.rs"]
    pub mod copy_label_button;
    #[path = "in_view.rs"]
    pub mod in_view;
    #[path = "lab_tile.rs"]
    pub mod lab_tile;
    #[path = "labs.rs"]
    pub mod labs;
    #[path = "passage_words.rs"]
    pub mod passage_words;
    #[path = "sql.rs"]
    pub mod sql;
    #[path = "use_container_width.rs"]
    pub mod use_container_width;
}

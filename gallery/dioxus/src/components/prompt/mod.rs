//! The components of the `prompt` category, read from the registry itself, so
//! the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/dioxus/components/prompt/prompt_01.rs"]
pub mod prompt_01;
#[path = "../../../../../registry/dioxus/components/prompt/prompt_02.rs"]
pub mod prompt_02;
#[path = "../../../../../registry/dioxus/components/prompt/prompt_03.rs"]
pub mod prompt_03;
#[path = "../../../../../registry/dioxus/components/prompt/prompt_04.rs"]
pub mod prompt_04;
#[path = "../../../../../registry/dioxus/components/prompt/prompt_05.rs"]
pub mod prompt_05;
#[path = "../../../../../registry/dioxus/components/prompt/prompt_06.rs"]
pub mod prompt_06;
#[path = "../../../../../registry/dioxus/components/prompt/prompt_07.rs"]
pub mod prompt_07;
#[path = "../../../../../registry/dioxus/components/prompt/prompt_08.rs"]
pub mod prompt_08;
#[path = "../../../../../registry/dioxus/components/prompt/prompt_09.rs"]
pub mod prompt_09;
#[path = "../../../../../registry/dioxus/components/prompt/prompt_10.rs"]
pub mod prompt_10;
#[path = "../../../../../registry/dioxus/components/prompt/prompt_11.rs"]
pub mod prompt_11;
#[path = "../../../../../registry/dioxus/components/prompt/prompt_12.rs"]
pub mod prompt_12;
#[path = "../../../../../registry/dioxus/components/prompt/prompt_13.rs"]
pub mod prompt_13;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/dioxus/components/prompt/parts"]
pub mod parts {
    #[path = "clock.rs"]
    pub mod clock;
    #[path = "lab_tile.rs"]
    pub mod lab_tile;
    #[path = "labs.rs"]
    pub mod labs;
    #[path = "list_keys.rs"]
    pub mod list_keys;
    #[path = "marked.rs"]
    pub mod marked;
    #[path = "option_list.rs"]
    pub mod option_list;
    #[path = "use_active_row.rs"]
    pub mod use_active_row;
    #[path = "use_autosize.rs"]
    pub mod use_autosize;
}

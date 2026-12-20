//! The components of the `tree` category, read from the registry itself, so the
//! gallery shows the very code that `cargo ndekoui add` copies into a project.
//! The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/leptos/components/tree/tree_01.rs"]
pub mod tree_01;
#[path = "../../../../../registry/leptos/components/tree/tree_02.rs"]
pub mod tree_02;
#[path = "../../../../../registry/leptos/components/tree/tree_03.rs"]
pub mod tree_03;
#[path = "../../../../../registry/leptos/components/tree/tree_04.rs"]
pub mod tree_04;
#[path = "../../../../../registry/leptos/components/tree/tree_05.rs"]
pub mod tree_05;
#[path = "../../../../../registry/leptos/components/tree/tree_06.rs"]
pub mod tree_06;
#[path = "../../../../../registry/leptos/components/tree/tree_07.rs"]
pub mod tree_07;
#[path = "../../../../../registry/leptos/components/tree/tree_08.rs"]
pub mod tree_08;
#[path = "../../../../../registry/leptos/components/tree/tree_09.rs"]
pub mod tree_09;
#[path = "../../../../../registry/leptos/components/tree/tree_10.rs"]
pub mod tree_10;
#[path = "../../../../../registry/leptos/components/tree/tree_11.rs"]
pub mod tree_11;
#[path = "../../../../../registry/leptos/components/tree/tree_12.rs"]
pub mod tree_12;
#[path = "../../../../../registry/leptos/components/tree/tree_13.rs"]
pub mod tree_13;
#[path = "../../../../../registry/leptos/components/tree/tree_14.rs"]
pub mod tree_14;
#[path = "../../../../../registry/leptos/components/tree/tree_15.rs"]
pub mod tree_15;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/leptos/components/tree/parts"]
pub mod parts {
    #[path = "drag_status.rs"]
    pub mod drag_status;
    #[path = "item_checkbox.rs"]
    pub mod item_checkbox;
    #[path = "tree_data.rs"]
    pub mod tree_data;
    #[path = "tree_glyphs.rs"]
    pub mod tree_glyphs;
    #[path = "tree_rows.rs"]
    pub mod tree_rows;
}

//! The components of the `table` category, read from the registry itself, so
//! the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/dioxus/components/table/table_01.rs"]
pub mod table_01;
#[path = "../../../../../registry/dioxus/components/table/table_02.rs"]
pub mod table_02;
#[path = "../../../../../registry/dioxus/components/table/table_03.rs"]
pub mod table_03;
#[path = "../../../../../registry/dioxus/components/table/table_04.rs"]
pub mod table_04;
#[path = "../../../../../registry/dioxus/components/table/table_05.rs"]
pub mod table_05;
#[path = "../../../../../registry/dioxus/components/table/table_06.rs"]
pub mod table_06;
#[path = "../../../../../registry/dioxus/components/table/table_07.rs"]
pub mod table_07;
#[path = "../../../../../registry/dioxus/components/table/table_08.rs"]
pub mod table_08;
#[path = "../../../../../registry/dioxus/components/table/table_09.rs"]
pub mod table_09;
#[path = "../../../../../registry/dioxus/components/table/table_10.rs"]
pub mod table_10;
#[path = "../../../../../registry/dioxus/components/table/table_11.rs"]
pub mod table_11;
#[path = "../../../../../registry/dioxus/components/table/table_12.rs"]
pub mod table_12;
#[path = "../../../../../registry/dioxus/components/table/table_13.rs"]
pub mod table_13;
#[path = "../../../../../registry/dioxus/components/table/table_14.rs"]
pub mod table_14;
#[path = "../../../../../registry/dioxus/components/table/table_15.rs"]
pub mod table_15;
#[path = "../../../../../registry/dioxus/components/table/table_16.rs"]
pub mod table_16;
#[path = "../../../../../registry/dioxus/components/table/table_17.rs"]
pub mod table_17;
#[path = "../../../../../registry/dioxus/components/table/table_18.rs"]
pub mod table_18;
#[path = "../../../../../registry/dioxus/components/table/table_19.rs"]
pub mod table_19;
#[path = "../../../../../registry/dioxus/components/table/table_20.rs"]
pub mod table_20;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/dioxus/components/table/parts"]
pub mod parts {
    #[path = "account_table.rs"]
    pub mod account_table;
    #[path = "accounts.rs"]
    pub mod accounts;
    #[path = "employees.rs"]
    pub mod employees;
    #[path = "resize_handle.rs"]
    pub mod resize_handle;
    #[path = "sort_glyph.rs"]
    pub mod sort_glyph;
}

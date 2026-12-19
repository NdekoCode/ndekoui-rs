//! The components of the `popover` category, read from the registry itself, so
//! the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/dioxus/components/popover/popover_01.rs"]
pub mod popover_01;
#[path = "../../../../../registry/dioxus/components/popover/popover_02.rs"]
pub mod popover_02;
#[path = "../../../../../registry/dioxus/components/popover/popover_03.rs"]
pub mod popover_03;
#[path = "../../../../../registry/dioxus/components/popover/popover_04.rs"]
pub mod popover_04;
#[path = "../../../../../registry/dioxus/components/popover/popover_05.rs"]
pub mod popover_05;
#[path = "../../../../../registry/dioxus/components/popover/popover_06.rs"]
pub mod popover_06;
#[path = "../../../../../registry/dioxus/components/popover/popover_07.rs"]
pub mod popover_07;
#[path = "../../../../../registry/dioxus/components/popover/popover_08.rs"]
pub mod popover_08;
#[path = "../../../../../registry/dioxus/components/popover/popover_09.rs"]
pub mod popover_09;
#[path = "../../../../../registry/dioxus/components/popover/popover_10.rs"]
pub mod popover_10;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/dioxus/components/popover/parts"]
pub mod parts {
    #[path = "emoji_data.rs"]
    pub mod emoji_data;
    #[path = "emoji_field.rs"]
    pub mod emoji_field;
    #[path = "notification_inbox.rs"]
    pub mod notification_inbox;
}

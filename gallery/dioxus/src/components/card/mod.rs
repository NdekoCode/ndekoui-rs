//! The components of the `card` category, read from the registry itself, so the
//! gallery shows the very code that `cargo ndekoui add` copies into a project.
//! The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/dioxus/components/card/card_01.rs"]
pub mod card_01;
#[path = "../../../../../registry/dioxus/components/card/card_02.rs"]
pub mod card_02;
#[path = "../../../../../registry/dioxus/components/card/card_03.rs"]
pub mod card_03;
#[path = "../../../../../registry/dioxus/components/card/card_04.rs"]
pub mod card_04;
#[path = "../../../../../registry/dioxus/components/card/card_05.rs"]
pub mod card_05;
#[path = "../../../../../registry/dioxus/components/card/card_06.rs"]
pub mod card_06;
#[path = "../../../../../registry/dioxus/components/card/card_07.rs"]
pub mod card_07;
#[path = "../../../../../registry/dioxus/components/card/card_08.rs"]
pub mod card_08;
#[path = "../../../../../registry/dioxus/components/card/card_09.rs"]
pub mod card_09;
#[path = "../../../../../registry/dioxus/components/card/card_10.rs"]
pub mod card_10;
#[path = "../../../../../registry/dioxus/components/card/card_11.rs"]
pub mod card_11;
#[path = "../../../../../registry/dioxus/components/card/card_12.rs"]
pub mod card_12;
#[path = "../../../../../registry/dioxus/components/card/card_13.rs"]
pub mod card_13;
#[path = "../../../../../registry/dioxus/components/card/card_14.rs"]
pub mod card_14;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/dioxus/components/card/parts"]
pub mod parts {
    #[path = "deck.rs"]
    pub mod deck;
    #[path = "keys.rs"]
    pub mod keys;
    #[path = "people.rs"]
    pub mod people;
    #[path = "pressed_shape.rs"]
    pub mod pressed_shape;
    #[path = "sample_note.rs"]
    pub mod sample_note;
    #[path = "ticket.rs"]
    pub mod ticket;
    #[path = "use_card_demo.rs"]
    pub mod use_card_demo;
    #[path = "use_peek.rs"]
    pub mod use_peek;
}

//! The components of the `modal` category, read from the registry itself, so
//! the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/leptos/components/modal/modal_01.rs"]
pub mod modal_01;
#[path = "../../../../../registry/leptos/components/modal/modal_02.rs"]
pub mod modal_02;
#[path = "../../../../../registry/leptos/components/modal/modal_03.rs"]
pub mod modal_03;
#[path = "../../../../../registry/leptos/components/modal/modal_04.rs"]
pub mod modal_04;
#[path = "../../../../../registry/leptos/components/modal/modal_05.rs"]
pub mod modal_05;
#[path = "../../../../../registry/leptos/components/modal/modal_06.rs"]
pub mod modal_06;
#[path = "../../../../../registry/leptos/components/modal/modal_07.rs"]
pub mod modal_07;
#[path = "../../../../../registry/leptos/components/modal/modal_08.rs"]
pub mod modal_08;
#[path = "../../../../../registry/leptos/components/modal/modal_09.rs"]
pub mod modal_09;
#[path = "../../../../../registry/leptos/components/modal/modal_10.rs"]
pub mod modal_10;
#[path = "../../../../../registry/leptos/components/modal/modal_11.rs"]
pub mod modal_11;
#[path = "../../../../../registry/leptos/components/modal/modal_12.rs"]
pub mod modal_12;
#[path = "../../../../../registry/leptos/components/modal/modal_13.rs"]
pub mod modal_13;
#[path = "../../../../../registry/leptos/components/modal/modal_14.rs"]
pub mod modal_14;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/leptos/components/modal/parts"]
pub mod parts {
    #[path = "action_button.rs"]
    pub mod action_button;
    #[path = "address_field.rs"]
    pub mod address_field;
    #[path = "choice_segments.rs"]
    pub mod choice_segments;
    #[path = "copy_button.rs"]
    pub mod copy_button;
    #[path = "invite_emails.rs"]
    pub mod invite_emails;
    #[path = "modal_frame.rs"]
    pub mod modal_frame;
    #[path = "motion.rs"]
    pub mod motion;
    #[path = "people.rs"]
    pub mod people;
    #[path = "person_avatar.rs"]
    pub mod person_avatar;
    #[path = "role_select.rs"]
    pub mod role_select;
    #[path = "swap.rs"]
    pub mod swap;
}

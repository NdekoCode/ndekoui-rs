//! The components of the `aside` category, read from the registry itself, so
//! the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/dioxus/components/aside/aside_01.rs"]
pub mod aside_01;
#[path = "../../../../../registry/dioxus/components/aside/aside_02.rs"]
pub mod aside_02;
#[path = "../../../../../registry/dioxus/components/aside/aside_03.rs"]
pub mod aside_03;
#[path = "../../../../../registry/dioxus/components/aside/aside_04.rs"]
pub mod aside_04;
#[path = "../../../../../registry/dioxus/components/aside/aside_05.rs"]
pub mod aside_05;
#[path = "../../../../../registry/dioxus/components/aside/aside_06.rs"]
pub mod aside_06;
#[path = "../../../../../registry/dioxus/components/aside/aside_07.rs"]
pub mod aside_07;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/dioxus/components/aside/parts"]
pub mod parts {
    #[path = "aside_frame.rs"]
    pub mod aside_frame;
    #[path = "copy_icon_button.rs"]
    pub mod copy_icon_button;
    #[path = "motion.rs"]
    pub mod motion;
    #[path = "people.rs"]
    pub mod people;
    #[path = "person_avatar.rs"]
    pub mod person_avatar;
    #[path = "swap.rs"]
    pub mod swap;
    #[path = "task_meta.rs"]
    pub mod task_meta;
}

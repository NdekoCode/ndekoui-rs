//! The components of the `effect` category, read from the registry itself, so
//! the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/leptos/components/effect/effect_01.rs"]
pub mod effect_01;
#[path = "../../../../../registry/leptos/components/effect/effect_02.rs"]
pub mod effect_02;
#[path = "../../../../../registry/leptos/components/effect/effect_03.rs"]
pub mod effect_03;
#[path = "../../../../../registry/leptos/components/effect/effect_04.rs"]
pub mod effect_04;
#[path = "../../../../../registry/leptos/components/effect/effect_05.rs"]
pub mod effect_05;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/leptos/components/effect/parts"]
pub mod parts {
    #[path = "flap.rs"]
    pub mod flap;
    #[path = "follower.rs"]
    pub mod follower;
    #[path = "on_screen.rs"]
    pub mod on_screen;
    #[path = "page.rs"]
    pub mod page;
    #[path = "rounded.rs"]
    pub mod rounded;
    #[path = "use_hover.rs"]
    pub mod use_hover;
}

//! The components of the `text_effect` category, read from the registry itself,
//! so the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/leptos/components/text_effect/text_effect_01.rs"]
pub mod text_effect_01;
#[path = "../../../../../registry/leptos/components/text_effect/text_effect_02.rs"]
pub mod text_effect_02;
#[path = "../../../../../registry/leptos/components/text_effect/text_effect_03.rs"]
pub mod text_effect_03;
#[path = "../../../../../registry/leptos/components/text_effect/text_effect_04.rs"]
pub mod text_effect_04;
#[path = "../../../../../registry/leptos/components/text_effect/text_effect_05.rs"]
pub mod text_effect_05;
#[path = "../../../../../registry/leptos/components/text_effect/text_effect_06.rs"]
pub mod text_effect_06;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/leptos/components/text_effect/parts"]
pub mod parts {
    #[path = "animate.rs"]
    pub mod animate;
    #[path = "use_hover.rs"]
    pub mod use_hover;
    #[path = "use_play_while_seen.rs"]
    pub mod use_play_while_seen;
}

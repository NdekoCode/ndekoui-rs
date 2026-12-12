//! The components of the `background` category, read from the registry itself,
//! so the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/leptos/components/background/background_01.rs"]
pub mod background_01;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/leptos/components/background/parts"]
pub mod parts {
    #[path = "demo_band.rs"]
    pub mod demo_band;
    #[path = "hue.rs"]
    pub mod hue;
    #[path = "loops.rs"]
    pub mod loops;
    #[path = "showing.rs"]
    pub mod showing;
    #[path = "soft_field.rs"]
    pub mod soft_field;
}

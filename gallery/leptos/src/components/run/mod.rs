//! The components of the `run` category, read from the registry itself, so the
//! gallery shows the very code that `cargo ndekoui add` copies into a project.
//! The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/leptos/components/run/run_13.rs"]
pub mod run_13;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/leptos/components/run/parts"]
pub mod parts {
    #[path = "pricing_page.rs"]
    pub mod pricing_page;
}

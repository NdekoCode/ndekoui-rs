//! The components of the `run` category, read from the registry itself, so the
//! gallery shows the very code that `cargo ndekoui add` copies into a project.
//! The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/leptos/components/run/run_01.rs"]
pub mod run_01;
#[path = "../../../../../registry/leptos/components/run/run_02.rs"]
pub mod run_02;
#[path = "../../../../../registry/leptos/components/run/run_03.rs"]
pub mod run_03;
#[path = "../../../../../registry/leptos/components/run/run_04.rs"]
pub mod run_04;
#[path = "../../../../../registry/leptos/components/run/run_05.rs"]
pub mod run_05;
#[path = "../../../../../registry/leptos/components/run/run_06.rs"]
pub mod run_06;
#[path = "../../../../../registry/leptos/components/run/run_07.rs"]
pub mod run_07;
#[path = "../../../../../registry/leptos/components/run/run_08.rs"]
pub mod run_08;
#[path = "../../../../../registry/leptos/components/run/run_09.rs"]
pub mod run_09;
#[path = "../../../../../registry/leptos/components/run/run_10.rs"]
pub mod run_10;
#[path = "../../../../../registry/leptos/components/run/run_11.rs"]
pub mod run_11;
#[path = "../../../../../registry/leptos/components/run/run_12.rs"]
pub mod run_12;
#[path = "../../../../../registry/leptos/components/run/run_13.rs"]
pub mod run_13;
#[path = "../../../../../registry/leptos/components/run/run_14.rs"]
pub mod run_14;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/leptos/components/run/parts"]
pub mod parts {
    #[path = "collapse.rs"]
    pub mod collapse;
    #[path = "compact_offer.rs"]
    pub mod compact_offer;
    #[path = "context.rs"]
    pub mod context;
    #[path = "context_header.rs"]
    pub mod context_header;
    #[path = "pricing_page.rs"]
    pub mod pricing_page;
    #[path = "scenario.rs"]
    pub mod scenario;
    #[path = "token_count.rs"]
    pub mod token_count;
    #[path = "treemap.rs"]
    pub mod treemap;
    #[path = "use_context_demo.rs"]
    pub mod use_context_demo;
    #[path = "use_open_state.rs"]
    pub mod use_open_state;
    #[path = "use_own_clock.rs"]
    pub mod use_own_clock;
}

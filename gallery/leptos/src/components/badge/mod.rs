//! The components of the `badge` category, read from the registry itself, so
//! the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/leptos/components/badge/badge_01.rs"]
pub mod badge_01;
#[path = "../../../../../registry/leptos/components/badge/badge_02.rs"]
pub mod badge_02;
#[path = "../../../../../registry/leptos/components/badge/badge_03.rs"]
pub mod badge_03;
#[path = "../../../../../registry/leptos/components/badge/badge_04.rs"]
pub mod badge_04;
#[path = "../../../../../registry/leptos/components/badge/badge_05.rs"]
pub mod badge_05;
#[path = "../../../../../registry/leptos/components/badge/badge_06.rs"]
pub mod badge_06;
#[path = "../../../../../registry/leptos/components/badge/badge_07.rs"]
pub mod badge_07;
#[path = "../../../../../registry/leptos/components/badge/badge_08.rs"]
pub mod badge_08;
#[path = "../../../../../registry/leptos/components/badge/badge_09.rs"]
pub mod badge_09;
#[path = "../../../../../registry/leptos/components/badge/badge_10.rs"]
pub mod badge_10;
#[path = "../../../../../registry/leptos/components/badge/badge_11.rs"]
pub mod badge_11;
#[path = "../../../../../registry/leptos/components/badge/badge_12.rs"]
pub mod badge_12;
#[path = "../../../../../registry/leptos/components/badge/badge_13.rs"]
pub mod badge_13;
#[path = "../../../../../registry/leptos/components/badge/badge_14.rs"]
pub mod badge_14;
#[path = "../../../../../registry/leptos/components/badge/badge_15.rs"]
pub mod badge_15;
#[path = "../../../../../registry/leptos/components/badge/badge_16.rs"]
pub mod badge_16;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/leptos/components/badge/parts"]
pub mod parts {
    #[path = "scan_cells.rs"]
    pub mod scan_cells;
    #[path = "scan_pattern.rs"]
    pub mod scan_pattern;
    #[path = "seal_ring.rs"]
    pub mod seal_ring;
    #[path = "use_hover.rs"]
    pub mod use_hover;
    #[path = "use_play_while_seen.rs"]
    pub mod use_play_while_seen;
}

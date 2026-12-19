//! The components of the `review` category, read from the registry itself, so
//! the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/dioxus/components/review/review_01.rs"]
pub mod review_01;
#[path = "../../../../../registry/dioxus/components/review/review_02.rs"]
pub mod review_02;
#[path = "../../../../../registry/dioxus/components/review/review_03.rs"]
pub mod review_03;
#[path = "../../../../../registry/dioxus/components/review/review_04.rs"]
pub mod review_04;
#[path = "../../../../../registry/dioxus/components/review/review_05.rs"]
pub mod review_05;
#[path = "../../../../../registry/dioxus/components/review/review_06.rs"]
pub mod review_06;
#[path = "../../../../../registry/dioxus/components/review/review_07.rs"]
pub mod review_07;
#[path = "../../../../../registry/dioxus/components/review/review_08.rs"]
pub mod review_08;
#[path = "../../../../../registry/dioxus/components/review/review_09.rs"]
pub mod review_09;
#[path = "../../../../../registry/dioxus/components/review/review_10.rs"]
pub mod review_10;
#[path = "../../../../../registry/dioxus/components/review/review_11.rs"]
pub mod review_11;
#[path = "../../../../../registry/dioxus/components/review/review_12.rs"]
pub mod review_12;
#[path = "../../../../../registry/dioxus/components/review/review_13.rs"]
pub mod review_13;
#[path = "../../../../../registry/dioxus/components/review/review_14.rs"]
pub mod review_14;
#[path = "../../../../../registry/dioxus/components/review/review_15.rs"]
pub mod review_15;
#[path = "../../../../../registry/dioxus/components/review/review_16.rs"]
pub mod review_16;
#[path = "../../../../../registry/dioxus/components/review/review_17.rs"]
pub mod review_17;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/dioxus/components/review/parts"]
pub mod parts {
    #[path = "diff.rs"]
    pub mod diff;
    #[path = "keys.rs"]
    pub mod keys;
    #[path = "path_parts.rs"]
    pub mod path_parts;
    #[path = "risk_badge.rs"]
    pub mod risk_badge;
    #[path = "settled_line.rs"]
    pub mod settled_line;
    #[path = "shake.rs"]
    pub mod shake;
    #[path = "use_container_width.rs"]
    pub mod use_container_width;
    #[path = "use_focus_hand_off.rs"]
    pub mod use_focus_hand_off;
}

//! The components of the `background` category, read from the registry itself,
//! so the gallery shows the very code that `cargo ndekoui add` copies into a
//! project. The translator's `pages.mjs` writes this file.

#[path = "../../../../../registry/leptos/components/background/background_01.rs"]
pub mod background_01;
#[path = "../../../../../registry/leptos/components/background/background_02.rs"]
pub mod background_02;
#[path = "../../../../../registry/leptos/components/background/background_03.rs"]
pub mod background_03;
#[path = "../../../../../registry/leptos/components/background/background_04.rs"]
pub mod background_04;
#[path = "../../../../../registry/leptos/components/background/background_05.rs"]
pub mod background_05;
#[path = "../../../../../registry/leptos/components/background/background_06.rs"]
pub mod background_06;
#[path = "../../../../../registry/leptos/components/background/background_07.rs"]
pub mod background_07;
#[path = "../../../../../registry/leptos/components/background/background_08.rs"]
pub mod background_08;
#[path = "../../../../../registry/leptos/components/background/background_09.rs"]
pub mod background_09;
#[path = "../../../../../registry/leptos/components/background/background_10.rs"]
pub mod background_10;
#[path = "../../../../../registry/leptos/components/background/background_11.rs"]
pub mod background_11;
#[path = "../../../../../registry/leptos/components/background/background_12.rs"]
pub mod background_12;

/// The parts the components of the category share. Some serve
/// components not ported yet, which would read the rest.
#[allow(dead_code)]
#[path = "../../../../../registry/leptos/components/background/parts"]
pub mod parts {
    #[path = "aim.rs"]
    pub mod aim;
    #[path = "demo_band.rs"]
    pub mod demo_band;
    #[path = "frame_loop.rs"]
    pub mod frame_loop;
    #[path = "hue.rs"]
    pub mod hue;
    #[path = "loops.rs"]
    pub mod loops;
    #[path = "math.rs"]
    pub mod math;
    #[path = "pointer.rs"]
    pub mod pointer;
    #[path = "seeded.rs"]
    pub mod seeded;
    #[path = "showing.rs"]
    pub mod showing;
    #[path = "soft_field.rs"]
    pub mod soft_field;
    #[path = "stage.rs"]
    pub mod stage;
    #[path = "stage_canvas.rs"]
    pub mod stage_canvas;
    #[path = "surface.rs"]
    pub mod surface;
    #[path = "use_cells.rs"]
    pub mod use_cells;
}

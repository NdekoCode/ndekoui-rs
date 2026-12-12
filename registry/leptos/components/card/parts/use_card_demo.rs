//! What every card demo shares: the demonstration, and the box that keeps
//! its tallest height so a round never moves the page.

use leptos::html::Div;

use crate::components::hooks::use_autoplay::{
    Autoplay, AutoplayOptions, AutoplayStep, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;

/// Plays the card's demonstration on the `div` that takes `node_ref`, and
/// keeps that box at its tallest height.
pub fn use_card_demo(steps: Vec<AutoplayStep>, options: AutoplayOptions) -> Autoplay<Div> {
    let demo = use_autoplay::<Div>(steps, options);
    use_kept_height(demo.node_ref);
    demo
}

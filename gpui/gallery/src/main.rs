//! Shows one item in a window: `cargo run -- item=button-01&theme=rust&mode=dark`.

use ndekoui_gpui_gallery::catalogue::SHELVES;
use ndekoui_gpui_gallery::stage::start;
use ndekoui_gpui_gallery::{docs, kit};

fn main() {
    let mut shelves = vec![docs::PAGES, kit::PAGES];
    shelves.extend(SHELVES.iter().map(|(_, pages)| *pages));
    start(&shelves);
}

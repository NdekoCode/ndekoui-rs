use ndekoui_gpui::prelude::*;

use crate::components::crypto::parts::swap_card::SwapCard;

pub struct Crypto06 {
    key: Key,
}

component!(Crypto06);
ndekoui_gpui::default_new!(Crypto06);

#[allow(dead_code)]
impl Crypto06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Crypto06 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        SwapCard::new()
    }
}

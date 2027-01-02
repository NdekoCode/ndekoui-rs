use ndekoui_gpui::input_mask::use_mask_input;
use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const PLATE_MASK: &str = "AA99 AAA";

const PLATE_PLACEHOLDER: &str = "";

pub struct Input55 {
    key: Key,
}

component!(Input55);
ndekoui_gpui::default_new!(Input55);

#[allow(dead_code)]
impl Input55 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input55 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let plate = use_mask_input(window, cx, PLATE_MASK, PLATE_PLACEHOLDER);

        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("License plate"))
            .child(
                Input::new()
                    .placeholder("AB12 CDE")
                    .on_mounted(move |focus| plate.on_mounted(focus)),
            )
    }
}

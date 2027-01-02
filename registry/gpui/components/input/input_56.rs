use ndekoui_gpui::input_mask::use_mask_input;
use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const TIMESTAMP_MASK: &str = "99:99:99";

const TIMESTAMP_PLACEHOLDER: &str = "-";

pub struct Input56 {
    key: Key,
}

component!(Input56);
ndekoui_gpui::default_new!(Input56);

#[allow(dead_code)]
impl Input56 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input56 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let timestamp = use_mask_input(window, cx, TIMESTAMP_MASK, TIMESTAMP_PLACEHOLDER);

        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Timestamp"))
            .child(
                Input::new()
                    .look(Look::new().tabular())
                    .placeholder("00:00:00")
                    .on_mounted(move |focus| timestamp.on_mounted(focus)),
            )
    }
}

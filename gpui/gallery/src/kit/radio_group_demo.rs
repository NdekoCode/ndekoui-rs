use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

pub struct RadioGroupDemo {
    key: Key,
}

component!(RadioGroupDemo);
ndekoui_gpui::default_new!(RadioGroupDemo);

#[allow(dead_code)]
impl RadioGroupDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for RadioGroupDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        RadioGroup::new()
            .default_value("weekly")
            .aria_label("Digest frequency")
            .child(
                Label::new()
                    .child(RadioGroupItem::new().value("daily"))
                    .child("Daily digest"),
            )
            .child(
                Label::new()
                    .child(RadioGroupItem::new().value("weekly"))
                    .child("Weekly digest"),
            )
            .child(
                Label::new()
                    .child(RadioGroupItem::new().value("never"))
                    .child("No digest"),
            )
    }
}

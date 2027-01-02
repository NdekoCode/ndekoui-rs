use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

fn narrow_thumb_look() -> Look {
    Look::new().descendants("*", |look| {
        look.when_data("index", |look| {
            look.h_6()
                .w_2p5()
                .rounded_full()
                .border_3()
                .border_color(theme().card)
                .bg(theme().primary)
                .shadow_none()
        })
    })
}

pub struct Slider05 {
    key: Key,
}

component!(Slider05);
ndekoui_gpui::default_new!(Slider05);

#[allow(dead_code)]
impl Slider05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider05 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let default_value = vec![25.0];
        let thumb_labels = vec!["Blur radius".to_string()];
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(Label::new().child("Blur radius"))
            .child(
                Slider::new()
                    .look(narrow_thumb_look())
                    .default_value(default_value)
                    .thumb_labels(thumb_labels),
            )
    }
}

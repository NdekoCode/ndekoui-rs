use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

pub struct Textarea19 {
    key: Key,
}

component!(Textarea19);
ndekoui_gpui::default_new!(Textarea19);

#[allow(dead_code)]
impl Textarea19 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Textarea19 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(Label::new().r#for(id.clone()).child("Message"))
            .child(
                Textarea::new()
                    .look(
                        Look::new()
                            .using(|look, vars| look.max_h(vars.lh(6.0)))
                            .min_h_8()
                            .py_1p5(),
                    )
                    .id(id)
                    .placeholder("Write a message"),
            )
    }
}

use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::{SelectNative, SelectOption};

pub struct Select10 {
    key: Key,
}

component!(Select10);
ndekoui_gpui::default_new!(Select10);

#[allow(dead_code)]
impl Select10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(Label::new().r#for(id.clone()).child("Framework"))
            .child(
                div().look(Look::new().w_fit()).child(
                    SelectNative::new()
                        .id(id)
                        .child(SelectOption::new().value("react").child("React"))
                        .child(SelectOption::new().value("nextjs").child("Next.js"))
                        .child(SelectOption::new().value("astro").child("Astro"))
                        .child(SelectOption::new().value("gatsby").child("Gatsby")),
                ),
            )
    }
}

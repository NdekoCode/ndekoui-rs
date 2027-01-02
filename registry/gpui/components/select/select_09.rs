use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::{SelectNative, SelectOption};

pub struct Select09 {
    key: Key,
}

component!(Select09);
ndekoui_gpui::default_new!(Select09);

#[allow(dead_code)]
impl Select09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(
                Label::new()
                    .look(Look::new().gap_1())
                    .r#for(id.clone())
                    .child("Framework")
                    .child(
                        div()
                            .look(Look::new().text_color(theme().destructive_ink))
                            .data("aria-hidden", true)
                            .child("*"),
                    ),
            )
            .child(
                SelectNative::new()
                    .id(id)
                    .required(true)
                    .child(SelectOption::new().value("react").child("React"))
                    .child(SelectOption::new().value("nextjs").child("Next.js"))
                    .child(SelectOption::new().value("astro").child("Astro"))
                    .child(SelectOption::new().value("gatsby").child("Gatsby")),
            )
    }
}

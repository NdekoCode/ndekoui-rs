use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::{SelectNative, SelectOption};

pub struct Select06 {
    key: Key,
}

component!(Select06);
ndekoui_gpui::default_new!(Select06);

#[allow(dead_code)]
impl Select06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(Label::new().r#for(id.clone()).child("Framework"))
            .child(
                SelectNative::new()
                    .id(id)
                    .aria_invalid(true)
                    .child(SelectOption::new().value("react").child("React"))
                    .child(SelectOption::new().value("nextjs").child("Next.js"))
                    .child(SelectOption::new().value("astro").child("Astro"))
                    .child(
                        SelectOption::new()
                            .value("gatsby")
                            .selected(true)
                            .child("Gatsby"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().destructive_ink)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Gatsby is not available on the free plan. Pick another framework."),
            )
    }
}

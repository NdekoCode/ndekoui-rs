use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::{SelectNative, SelectOption};

pub struct Select07 {
    key: Key,
}

component!(Select07);
ndekoui_gpui::default_new!(Select07);

#[allow(dead_code)]
impl Select07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(Label::new().r#for(id.clone()).child("Framework"))
            .child(
                SelectNative::new()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.05))
                            .shadow_none()
                            .ring_color(transparent_black())
                            .dark(|look| {
                                look.bg(theme().foreground.opacity(0.07))
                                    .ring_color(transparent_black())
                            }),
                    )
                    .id(id)
                    .child(SelectOption::new().value("react").child("React"))
                    .child(SelectOption::new().value("nextjs").child("Next.js"))
                    .child(SelectOption::new().value("astro").child("Astro"))
                    .child(SelectOption::new().value("gatsby").child("Gatsby")),
            )
    }
}

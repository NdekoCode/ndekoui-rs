use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::{SelectNative, SelectOption};

pub struct Select05 {
    key: Key,
}

component!(Select05);
ndekoui_gpui::default_new!(Select05);

#[allow(dead_code)]
impl Select05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(Label::new().r#for(id.clone()).child("Framework"))
            .child(
                SelectNative::new()
                    .look(
                        Look::new()
                            .ring_color(theme().primary.opacity(0.4))
                            .focus_visible(|look| {
                                look.border_color(theme().primary.opacity(0.6))
                                    .ring_color(theme().primary.opacity(0.25))
                            })
                            .dark(|look| {
                                look.ring_color(theme().primary.opacity(0.45))
                                    .focus_visible(|look| {
                                        look.border_color(theme().primary.opacity(0.6))
                                    })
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

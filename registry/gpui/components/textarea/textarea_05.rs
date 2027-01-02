use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

pub struct Textarea05 {
    key: Key,
}

component!(Textarea05);
ndekoui_gpui::default_new!(Textarea05);

#[allow(dead_code)]
impl Textarea05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Textarea05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(Label::new().r#for(id.clone()).child("Project brief"))
            .child(
                Textarea::new()
                    .look(
                        Look::new()
                            .focus_visible(|look| {
                                look.border_color(theme().primary.opacity(0.6))
                                    .ring_color(theme().primary.opacity(0.2))
                            })
                            .dark(|look| {
                                look.focus_visible(|look| {
                                    look.border_color(theme().primary.opacity(0.6))
                                        .ring_color(theme().primary.opacity(0.3))
                                })
                            }),
                    )
                    .id(id)
                    .placeholder("Describe the goal in a few lines"),
            )
    }
}

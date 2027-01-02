use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

fn read_only_look() -> Look {
    Look::new()
        .when_data("readonly", |look| {
            look.bg(theme().foreground.opacity(0.03)).shadow_none()
        })
        .dark(|look| look.when_data("readonly", |look| look.bg(theme().foreground.opacity(0.02))))
}

pub struct Textarea18 {
    key: Key,
}

component!(Textarea18);
ndekoui_gpui::default_new!(Textarea18);

#[allow(dead_code)]
impl Textarea18 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Textarea18 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(Label::new().r#for(id.clone()).child("Release notes"))
            .child(
                Textarea::new()
                    .look(read_only_look())
                    .id(id)
                    .default_value(
                        "Version 2.4 adds offline drafts and fixes the sync delay on large projects.",
                    )
                    .readonly(true),
            )
    }
}

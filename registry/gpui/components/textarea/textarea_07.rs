use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

fn filled_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .shadow_none()
        .ring_color(transparent_black())
        .focus_visible(|look| look.bg(theme().card))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.06))
                .ring_color(transparent_black())
                .focus_visible(|look| look.bg(theme().foreground.opacity(0.04)))
        })
}

pub struct Textarea07 {
    key: Key,
}

component!(Textarea07);
ndekoui_gpui::default_new!(Textarea07);

#[allow(dead_code)]
impl Textarea07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Textarea07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(Label::new().r#for(id.clone()).child("Note to self"))
            .child(
                Textarea::new()
                    .look(filled_look())
                    .id(id)
                    .placeholder("Jot something down"),
            )
    }
}

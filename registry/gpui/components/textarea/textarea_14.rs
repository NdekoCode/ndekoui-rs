use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::textarea::Textarea;

const FILLED: &str = "filled";

fn raised_label_look(look: Look) -> Look {
    look.translate_y(relative(-0.5))
        .scale(0.85)
        .bg(theme().card)
        .text_color(theme().foreground)
}

fn floating_label_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .left_1p5()
        .top_0()
        .z(10)
        .origin(0.0, 0.5)
        .px_1()
        .text_size(px(13.0))
        .line_height(rems(1.25))
        .text_color(theme().muted_foreground)
        .translate_y(rems(0.5))
        .transition(Moves::MOVE | Moves::COLORS, 150, Curve::Standard)
        .group_focus_within("group", raised_label_look)
        .group_data("group", FILLED, raised_label_look)
}

pub struct Textarea14 {
    key: Key,
}

component!(Textarea14);
ndekoui_gpui::default_new!(Textarea14);

#[allow(dead_code)]
impl Textarea14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Textarea14 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let is_filled = use_signal(window, cx, || false);

        div()
            .look(Look::new().group("group").relative().w_full().max_w_80())
            .data(FILLED, is_filled())
            .child(
                Textarea::new()
                    .id(id.clone())
                    .placeholder(" ")
                    .on_value_change(move |text: String| is_filled.set(!text.is_empty())),
            )
            .child(
                html::label()
                    .r#for(id)
                    .look(floating_label_look())
                    .child("Describe the issue"),
            )
    }
}

use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

fn struck_label_look() -> Look {
    Look::new()
        .relative()
        .transition(Moves::COLORS, 200, Curve::Default)
        .peer_data("peer", "checked", |look| {
            look.text_color(theme().muted_foreground)
                .after(|look| look.scale_x(1.0))
        })
        .after(|look| {
            look.absolute()
                .left_0()
                .right_0()
                .top_1_2()
                .h_px()
                .translate_y(relative(-0.5))
                .origin(0.0, 0.5)
                .scale_x(0.0)
                .bg(theme().muted_foreground)
                .transition(Moves::MOVE, 200, Curve::Standard)
        })
}

pub struct Checkbox06 {
    key: Key,
}

component!(Checkbox06);
ndekoui_gpui::default_new!(Checkbox06);

#[allow(dead_code)]
impl Checkbox06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Checkbox06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_2()
                    .var("primary", theme().success)
                    .var("ring", theme().success),
            )
            .child(
                Checkbox::new()
                    .look(Look::new().rounded_full())
                    .id(id.clone())
                    .default_checked(true),
            )
            .child(
                Label::new()
                    .look(struck_label_look())
                    .r#for(id)
                    .child("Book the venue"),
            )
    }
}

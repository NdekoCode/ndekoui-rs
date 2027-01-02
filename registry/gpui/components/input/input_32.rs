use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

fn raised_label_look(look: Look) -> Look {
    look.bg(theme().card)
        .text_color(theme().foreground)
        .translate_y_calc(-0.5, px(-18.0))
        .scale(0.9)
}

fn floating_label_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .pointer_events_none()
        .absolute()
        .left_2()
        .top(relative(0.5))
        .z(10)
        .origin(0.0, 0.5)
        .translate_y(relative(-0.5))
        .rounded(theme().radius_sm)
        .px_1()
        .transition(Moves::MOVE | Moves::COLORS, 150, Curve::Out)
        .group_focus_within("group", raised_label_look)
        .group_data("group", "filled", raised_label_look)
}

pub struct Input32 {
    key: Key,
}

component!(Input32);
ndekoui_gpui::default_new!(Input32);

#[allow(dead_code)]
impl Input32 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input32 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().relative().w_full().max_w_80())
            .child(FieldLabel::new().look(floating_label_look()).child("Email"))
            .child(
                Input::new()
                    .size(ControlSize::Lg)
                    .r#type("email")
                    .placeholder(" "),
            )
    }
}

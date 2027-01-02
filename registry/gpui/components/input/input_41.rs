use ndekoui_gpui::aria_date_field::Label;
use ndekoui_gpui::aria_date_picker::{Button, DatePicker, Dialog, Group, Popover};
use ndekoui_gpui::icons::CalendarIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::calendar_rac::Calendar;
use crate::components::ui::datefield_rac::DateInput;
use crate::components::ui::label::label_recipe;

fn calendar_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .top_0()
        .bottom_0()
        .right_1()
        .z(10)
        .my_auto()
        .flex()
        .size_6()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .when_data("hovered", |look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .when_data("focus-visible", |look| {
            look.ring(px(3.0), theme().ring.opacity(0.25))
        })
}

fn popover_look() -> Look {
    Look::new()
        .surface_raised()
        .z(50)
        .rounded(theme().radius_xl)
        .p_2()
        .transition(Moves::OPACITY | Moves::MOVE, 150, Curve::OutStrong)
        .when_data("entering", |look| look.scale(0.95).opacity(0.0))
        .when_data("exiting", |look| {
            look.scale(0.95).opacity(0.0).transition_duration(100)
        })
}

pub struct Input41 {
    key: Key,
}

component!(Input41);
ndekoui_gpui::default_new!(Input41);

#[allow(dead_code)]
impl Input41 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input41 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        DatePicker::new()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_1p5())
            .child(Label::new().look(label_recipe()).child("Due date"))
            .child(
                Group::new()
                    .look(Look::new().relative().flex())
                    .child(DateInput::new().look(Look::new().pr_8()))
                    .child(
                        Button::new()
                            .look(calendar_button_look())
                            .child(CalendarIcon::new().look(Look::new().size_4())),
                    ),
            )
            .child(
                Popover::new().look(popover_look()).offset(6.0).child(
                    Dialog::new()
                        .look(Look::new().overflow_scroll())
                        .child(Calendar::new()),
                ),
            )
    }
}

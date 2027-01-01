use ndekoui_gpui::day_picker::{DayPickerMode, DaySelection};
use ndekoui_gpui::icons::ClockIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::input::Input;
use crate::components::ui::label::Label;

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn time_input_look() -> Look {
    Look::new().peer("peer").pl_8().tabular()
}

fn icon_slot_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .pointer_events_none()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .flex()
        .w_8()
        .items_center()
        .justify_center()
        .peer_data("peer", "disabled", |look| look.opacity(0.5))
}

pub struct CalendarDatePicker17 {
    key: Key,
}

component!(CalendarDatePicker17);
ndekoui_gpui::default_new!(CalendarDatePicker17);

#[allow(dead_code)]
impl CalendarDatePicker17 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker17 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let today = use_hook(window, cx, clock_today);
        let date = use_signal(window, cx, || DaySelection::Single(Some(today)));

        div()
            .look(card_look())
            .child(
                AnimatedCalendar::new(today)
                    .look(Look::new().p_2())
                    .mode(DayPickerMode::Single)
                    .selected(date())
                    .on_select(move |next| date.set(next)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .gap_3()
                            .px_3()
                            .pt_1()
                            .pb_3(),
                    )
                    .child(
                        Label::new()
                            .look(Look::new().text_xs().line_height(rems(1.0)))
                            .r#for(id.clone())
                            .child("Enter time"),
                    )
                    .child(
                        div()
                            .look(Look::new().relative().flex_grow_1())
                            .child(
                                Input::new()
                                    .look(time_input_look())
                                    .id(id.clone())
                                    .r#type("time")
                                    .default_value("12:00:00"),
                            )
                            .child(
                                div()
                                    .look(icon_slot_look())
                                    .child(ClockIcon::new().look(Look::new().size_4())),
                            ),
                    ),
            )
    }
}

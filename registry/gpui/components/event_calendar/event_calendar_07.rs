use gpui::ClickEvent;
use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

use super::parts::calendar_time::{Moment, now};
use super::parts::index::{
    CalendarEvent, DayEventsPanel, EventDialog, MiniMonth, default_start_of, use_event_editor,
    use_event_list,
};
use super::parts::sample_events::build_sample_events;

pub struct EventCalendar07 {
    key: Key,
}

component!(EventCalendar07);
ndekoui_gpui::default_new!(EventCalendar07);

#[allow(dead_code)]
impl EventCalendar07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for EventCalendar07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let list = use_event_list(window, cx, build_sample_events);
        let selected_day = use_signal(window, cx, now);
        let editor = use_event_editor(window, cx, list.clone());
        let create_on_selected_day = {
            let editor = editor.clone();
            let selected_day = selected_day.clone();
            move |_: ClickEvent| {
                let start = default_start_of(selected_day());
                editor.open_new_event(start);
            }
        };
        let pick_day = {
            let selected_day = selected_day.clone();
            move |day: Moment| selected_day.set(day)
        };
        let open_event = {
            let editor = editor.clone();
            move |event: CalendarEvent| editor.open_event(event)
        };
        let events = list.events;
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .container()
                    .w_full()
                    .max_w(rems(48.0))
                    .rounded(theme().radius_xl)
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .p_3()
                            .at_container(px(576.0), |look| look.flex_row().gap_6().p_4()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .w_fit()
                                    .flex_shrink_0()
                                    .flex_col()
                                    .gap_3()
                                    .at_container(px(576.0), |look| look.mx_0()),
                            )
                            .child(
                                MiniMonth::new(events())
                                    .selected(selected_day())
                                    .on_select(pick_day),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().w_full())
                                    .variant(ButtonVariant::Outline)
                                    .on_click(create_on_selected_day)
                                    .child(PlusIcon::new())
                                    .child("New event"),
                            ),
                    )
                    .child(
                        DayEventsPanel::new(events())
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .at_container(px(576.0), |look| look.pt_1p5()),
                            )
                            .day(selected_day())
                            .on_event_select(open_event),
                    ),
            )
            .child(EventDialog::new(editor))
    }
}

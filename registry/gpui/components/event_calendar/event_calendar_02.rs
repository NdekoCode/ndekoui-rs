use ndekoui_gpui::prelude::*;

use super::parts::index::{CalendarView, EventCalendar, use_event_list};
use super::parts::sample_events::build_sample_events;

pub struct EventCalendar02 {
    key: Key,
}

component!(EventCalendar02);
ndekoui_gpui::default_new!(EventCalendar02);

#[allow(dead_code)]
impl EventCalendar02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for EventCalendar02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let list = use_event_list(window, cx, build_sample_events);
        EventCalendar::new(list).views(vec![CalendarView::Month])
    }
}

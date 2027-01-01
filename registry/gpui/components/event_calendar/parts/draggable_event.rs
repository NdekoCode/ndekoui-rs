use gpui::ClickEvent;
use ndekoui_gpui::prelude::*;

use super::event_item::EventItem;
use super::types::{CalendarEvent, CalendarView};

fn height_style_of(height: Option<f64>) -> Look {
    let Some(height) = height else {
        return Look::new().h_auto();
    };
    Look::new().h(px(height as f32))
}

pub struct DraggableEvent {
    key: Key,
    event: CalendarEvent,
    view: CalendarView,
    show_time: bool,
    on_click: EventHandler<ClickEvent>,
    height: Option<f64>,
    is_first_day: bool,
    is_last_day: bool,
}

component!(DraggableEvent);

#[allow(dead_code)]
impl DraggableEvent {
    #[track_caller]
    pub fn new(event: CalendarEvent, view: CalendarView) -> Self {
        Self {
            key: Key::here(),
            event,
            view,
            show_time: false,
            on_click: Callback::new(|_| {}),
            height: None,
            is_first_day: true,
            is_last_day: true,
        }
    }

    pub fn show_time(mut self, show_time: bool) -> Self {
        self.show_time = show_time;
        self
    }

    pub fn on_click(mut self, on_click: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_click = Callback::new(on_click);
        self
    }

    pub fn height(mut self, height: f64) -> Self {
        self.height = Some(height);
        self
    }

    pub fn is_first_day(mut self, is_first_day: bool) -> Self {
        self.is_first_day = is_first_day;
        self
    }

    pub fn is_last_day(mut self, is_last_day: bool) -> Self {
        self.is_last_day = is_last_day;
        self
    }
}

impl RenderOnce for DraggableEvent {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            event,
            view,
            show_time,
            on_click,
            height,
            is_first_day,
            is_last_day,
            ..
        } = self;

        let style = height_style_of(height);
        div().look(cn([style, Look::new()])).child(
            EventItem::new(event.clone(), view)
                .show_time(show_time)
                .is_first_day(is_first_day)
                .is_last_day(is_last_day)
                .on_click(move |event| on_click.call(event)),
        )
    }
}

use gpui::IntoElement;

use crate::components::event_calendar::event_calendar_01::EventCalendar01;
use crate::components::event_calendar::event_calendar_02::EventCalendar02;
use crate::components::event_calendar::event_calendar_03::EventCalendar03;
use crate::components::event_calendar::event_calendar_04::EventCalendar04;
use crate::components::event_calendar::event_calendar_05::EventCalendar05;
use crate::components::event_calendar::event_calendar_06::EventCalendar06;
use crate::components::event_calendar::event_calendar_07::EventCalendar07;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "event-calendar-01",
        frame: Frame::Full,
        draw: || EventCalendar01::new().into_any_element(),
    },
    Page {
        name: "event-calendar-02",
        frame: Frame::Full,
        draw: || EventCalendar02::new().into_any_element(),
    },
    Page {
        name: "event-calendar-03",
        frame: Frame::Full,
        draw: || EventCalendar03::new().into_any_element(),
    },
    Page {
        name: "event-calendar-04",
        frame: Frame::Full,
        draw: || EventCalendar04::new().into_any_element(),
    },
    Page {
        name: "event-calendar-05",
        frame: Frame::Full,
        draw: || EventCalendar05::new().into_any_element(),
    },
    Page {
        name: "event-calendar-06",
        frame: Frame::Full,
        draw: || EventCalendar06::new().into_any_element(),
    },
    Page {
        name: "event-calendar-07",
        frame: Frame::Full,
        draw: || EventCalendar07::new().into_any_element(),
    },
];

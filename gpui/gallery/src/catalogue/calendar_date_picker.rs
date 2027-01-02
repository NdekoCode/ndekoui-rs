use gpui::IntoElement;

use crate::components::calendar_date_picker::calendar_date_picker_01::CalendarDatePicker01;
use crate::components::calendar_date_picker::calendar_date_picker_02::CalendarDatePicker02;
use crate::components::calendar_date_picker::calendar_date_picker_03::CalendarDatePicker03;
use crate::components::calendar_date_picker::calendar_date_picker_04::CalendarDatePicker04;
use crate::components::calendar_date_picker::calendar_date_picker_05::CalendarDatePicker05;
use crate::components::calendar_date_picker::calendar_date_picker_06::CalendarDatePicker06;
use crate::components::calendar_date_picker::calendar_date_picker_07::CalendarDatePicker07;
use crate::components::calendar_date_picker::calendar_date_picker_08::CalendarDatePicker08;
use crate::components::calendar_date_picker::calendar_date_picker_09::CalendarDatePicker09;
use crate::components::calendar_date_picker::calendar_date_picker_10::CalendarDatePicker10;
use crate::components::calendar_date_picker::calendar_date_picker_11::CalendarDatePicker11;
use crate::components::calendar_date_picker::calendar_date_picker_12::CalendarDatePicker12;
use crate::components::calendar_date_picker::calendar_date_picker_13::CalendarDatePicker13;
use crate::components::calendar_date_picker::calendar_date_picker_14::CalendarDatePicker14;
use crate::components::calendar_date_picker::calendar_date_picker_15::CalendarDatePicker15;
use crate::components::calendar_date_picker::calendar_date_picker_16::CalendarDatePicker16;
use crate::components::calendar_date_picker::calendar_date_picker_17::CalendarDatePicker17;
use crate::components::calendar_date_picker::calendar_date_picker_18::CalendarDatePicker18;
use crate::components::calendar_date_picker::calendar_date_picker_19::CalendarDatePicker19;
use crate::components::calendar_date_picker::calendar_date_picker_20::CalendarDatePicker20;
use crate::components::calendar_date_picker::calendar_date_picker_21::CalendarDatePicker21;
use crate::components::calendar_date_picker::calendar_date_picker_22::CalendarDatePicker22;
use crate::components::calendar_date_picker::calendar_date_picker_23::CalendarDatePicker23;
use crate::components::calendar_date_picker::calendar_date_picker_24::CalendarDatePicker24;
use crate::components::calendar_date_picker::calendar_date_picker_25::CalendarDatePicker25;
use crate::components::calendar_date_picker::calendar_date_picker_26::CalendarDatePicker26;
use crate::components::calendar_date_picker::calendar_date_picker_27::CalendarDatePicker27;
use crate::components::calendar_date_picker::calendar_date_picker_28::CalendarDatePicker28;
use crate::components::calendar_date_picker::calendar_date_picker_29::CalendarDatePicker29;
use crate::components::calendar_date_picker::calendar_date_picker_30::CalendarDatePicker30;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "calendar-date-picker-01",
        frame: Frame::Wide,
        draw: || CalendarDatePicker01::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-02",
        frame: Frame::Wide,
        draw: || CalendarDatePicker02::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-03",
        frame: Frame::Wide,
        draw: || CalendarDatePicker03::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-04",
        frame: Frame::Wide,
        draw: || CalendarDatePicker04::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-05",
        frame: Frame::Wide,
        draw: || CalendarDatePicker05::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-06",
        frame: Frame::Wide,
        draw: || CalendarDatePicker06::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-07",
        frame: Frame::Wide,
        draw: || CalendarDatePicker07::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-08",
        frame: Frame::Wide,
        draw: || CalendarDatePicker08::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-09",
        frame: Frame::Wide,
        draw: || CalendarDatePicker09::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-10",
        frame: Frame::Wide,
        draw: || CalendarDatePicker10::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-11",
        frame: Frame::Wide,
        draw: || CalendarDatePicker11::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-12",
        frame: Frame::Wide,
        draw: || CalendarDatePicker12::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-13",
        frame: Frame::Wide,
        draw: || CalendarDatePicker13::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-14",
        frame: Frame::Wide,
        draw: || CalendarDatePicker14::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-15",
        frame: Frame::Wide,
        draw: || CalendarDatePicker15::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-16",
        frame: Frame::Wide,
        draw: || CalendarDatePicker16::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-17",
        frame: Frame::Wide,
        draw: || CalendarDatePicker17::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-18",
        frame: Frame::Wide,
        draw: || CalendarDatePicker18::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-19",
        frame: Frame::Full,
        draw: || CalendarDatePicker19::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-20",
        frame: Frame::Full,
        draw: || CalendarDatePicker20::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-21",
        frame: Frame::Full,
        draw: || CalendarDatePicker21::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-22",
        frame: Frame::Full,
        draw: || CalendarDatePicker22::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-23",
        frame: Frame::Full,
        draw: || CalendarDatePicker23::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-24",
        frame: Frame::Full,
        draw: || CalendarDatePicker24::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-25",
        frame: Frame::Wide,
        draw: || CalendarDatePicker25::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-26",
        frame: Frame::Wide,
        draw: || CalendarDatePicker26::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-27",
        frame: Frame::Wide,
        draw: || CalendarDatePicker27::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-28",
        frame: Frame::Wide,
        draw: || CalendarDatePicker28::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-29",
        frame: Frame::Wide,
        draw: || CalendarDatePicker29::new().into_any_element(),
    },
    Page {
        name: "calendar-date-picker-30",
        frame: Frame::Wide,
        draw: || CalendarDatePicker30::new().into_any_element(),
    },
];

use gpui::IntoElement;

use crate::components::time_picker::time_picker_01::TimePicker01;
use crate::components::time_picker::time_picker_02::TimePicker02;
use crate::components::time_picker::time_picker_03::TimePicker03;
use crate::components::time_picker::time_picker_04::TimePicker04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "time-picker-01",
        frame: Frame::Wide,
        draw: || TimePicker01::new().into_any_element(),
    },
    Page {
        name: "time-picker-02",
        frame: Frame::Wide,
        draw: || TimePicker02::new().into_any_element(),
    },
    Page {
        name: "time-picker-03",
        frame: Frame::Compact,
        draw: || TimePicker03::new().into_any_element(),
    },
    Page {
        name: "time-picker-04",
        frame: Frame::Wide,
        draw: || TimePicker04::new().into_any_element(),
    },
];

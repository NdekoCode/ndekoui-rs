use gpui::IntoElement;

use crate::components::color_picker::color_picker_01::ColorPicker01;
use crate::components::color_picker::color_picker_02::ColorPicker02;
use crate::components::color_picker::color_picker_03::ColorPicker03;
use crate::components::color_picker::color_picker_04::ColorPicker04;
use crate::components::color_picker::color_picker_05::ColorPicker05;
use crate::components::color_picker::color_picker_06::ColorPicker06;
use crate::components::color_picker::color_picker_07::ColorPicker07;
use crate::components::color_picker::color_picker_08::ColorPicker08;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "color-picker-01",
        frame: Frame::Compact,
        draw: || ColorPicker01::new().into_any_element(),
    },
    Page {
        name: "color-picker-02",
        frame: Frame::Compact,
        draw: || ColorPicker02::new().into_any_element(),
    },
    Page {
        name: "color-picker-03",
        frame: Frame::Compact,
        draw: || ColorPicker03::new().into_any_element(),
    },
    Page {
        name: "color-picker-04",
        frame: Frame::Wide,
        draw: || ColorPicker04::new().into_any_element(),
    },
    Page {
        name: "color-picker-05",
        frame: Frame::Full,
        draw: || ColorPicker05::new().into_any_element(),
    },
    Page {
        name: "color-picker-06",
        frame: Frame::Wide,
        draw: || ColorPicker06::new().into_any_element(),
    },
    Page {
        name: "color-picker-07",
        frame: Frame::Wide,
        draw: || ColorPicker07::new().into_any_element(),
    },
    Page {
        name: "color-picker-08",
        frame: Frame::Compact,
        draw: || ColorPicker08::new().into_any_element(),
    },
];

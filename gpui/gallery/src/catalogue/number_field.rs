use gpui::IntoElement;

use crate::components::number_field::number_field_01::NumberField01;
use crate::components::number_field::number_field_02::NumberField02;
use crate::components::number_field::number_field_03::NumberField03;
use crate::components::number_field::number_field_04::NumberField04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "number-field-01",
        frame: Frame::Wide,
        draw: || NumberField01::new().into_any_element(),
    },
    Page {
        name: "number-field-02",
        frame: Frame::Compact,
        draw: || NumberField02::new().into_any_element(),
    },
    Page {
        name: "number-field-03",
        frame: Frame::Wide,
        draw: || NumberField03::new().into_any_element(),
    },
    Page {
        name: "number-field-04",
        frame: Frame::Compact,
        draw: || NumberField04::new().into_any_element(),
    },
];

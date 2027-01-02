use gpui::IntoElement;

use crate::components::phone_input::phone_input_01::PhoneInput01;
use crate::components::phone_input::phone_input_02::PhoneInput02;
use crate::components::phone_input::phone_input_03::PhoneInput03;
use crate::components::phone_input::phone_input_04::PhoneInput04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "phone-input-01",
        frame: Frame::Compact,
        draw: || PhoneInput01::new().into_any_element(),
    },
    Page {
        name: "phone-input-02",
        frame: Frame::Compact,
        draw: || PhoneInput02::new().into_any_element(),
    },
    Page {
        name: "phone-input-03",
        frame: Frame::Wide,
        draw: || PhoneInput03::new().into_any_element(),
    },
    Page {
        name: "phone-input-04",
        frame: Frame::Compact,
        draw: || PhoneInput04::new().into_any_element(),
    },
];

use gpui::IntoElement;

use crate::components::checkbox::checkbox_01::Checkbox01;
use crate::components::checkbox::checkbox_02::Checkbox02;
use crate::components::checkbox::checkbox_03::Checkbox03;
use crate::components::checkbox::checkbox_04::Checkbox04;
use crate::components::checkbox::checkbox_05::Checkbox05;
use crate::components::checkbox::checkbox_06::Checkbox06;
use crate::components::checkbox::checkbox_07::Checkbox07;
use crate::components::checkbox::checkbox_08::Checkbox08;
use crate::components::checkbox::checkbox_09::Checkbox09;
use crate::components::checkbox::checkbox_10::Checkbox10;
use crate::components::checkbox::checkbox_11::Checkbox11;
use crate::components::checkbox::checkbox_12::Checkbox12;
use crate::components::checkbox::checkbox_13::Checkbox13;
use crate::components::checkbox::checkbox_14::Checkbox14;
use crate::components::checkbox::checkbox_15::Checkbox15;
use crate::components::checkbox::checkbox_16::Checkbox16;
use crate::components::checkbox::checkbox_17::Checkbox17;
use crate::components::checkbox::checkbox_18::Checkbox18;
use crate::components::checkbox::checkbox_19::Checkbox19;
use crate::components::checkbox::checkbox_20::Checkbox20;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "checkbox-01",
        frame: Frame::Compact,
        draw: || Checkbox01::new().into_any_element(),
    },
    Page {
        name: "checkbox-02",
        frame: Frame::Compact,
        draw: || Checkbox02::new().into_any_element(),
    },
    Page {
        name: "checkbox-03",
        frame: Frame::Compact,
        draw: || Checkbox03::new().into_any_element(),
    },
    Page {
        name: "checkbox-04",
        frame: Frame::Compact,
        draw: || Checkbox04::new().into_any_element(),
    },
    Page {
        name: "checkbox-05",
        frame: Frame::Compact,
        draw: || Checkbox05::new().into_any_element(),
    },
    Page {
        name: "checkbox-06",
        frame: Frame::Compact,
        draw: || Checkbox06::new().into_any_element(),
    },
    Page {
        name: "checkbox-07",
        frame: Frame::Compact,
        draw: || Checkbox07::new().into_any_element(),
    },
    Page {
        name: "checkbox-08",
        frame: Frame::Compact,
        draw: || Checkbox08::new().into_any_element(),
    },
    Page {
        name: "checkbox-09",
        frame: Frame::Compact,
        draw: || Checkbox09::new().into_any_element(),
    },
    Page {
        name: "checkbox-10",
        frame: Frame::Compact,
        draw: || Checkbox10::new().into_any_element(),
    },
    Page {
        name: "checkbox-11",
        frame: Frame::Compact,
        draw: || Checkbox11::new().into_any_element(),
    },
    Page {
        name: "checkbox-12",
        frame: Frame::Compact,
        draw: || Checkbox12::new().into_any_element(),
    },
    Page {
        name: "checkbox-13",
        frame: Frame::Compact,
        draw: || Checkbox13::new().into_any_element(),
    },
    Page {
        name: "checkbox-14",
        frame: Frame::Compact,
        draw: || Checkbox14::new().into_any_element(),
    },
    Page {
        name: "checkbox-15",
        frame: Frame::Compact,
        draw: || Checkbox15::new().into_any_element(),
    },
    Page {
        name: "checkbox-16",
        frame: Frame::Compact,
        draw: || Checkbox16::new().into_any_element(),
    },
    Page {
        name: "checkbox-17",
        frame: Frame::Compact,
        draw: || Checkbox17::new().into_any_element(),
    },
    Page {
        name: "checkbox-18",
        frame: Frame::Compact,
        draw: || Checkbox18::new().into_any_element(),
    },
    Page {
        name: "checkbox-19",
        frame: Frame::Wide,
        draw: || Checkbox19::new().into_any_element(),
    },
    Page {
        name: "checkbox-20",
        frame: Frame::Compact,
        draw: || Checkbox20::new().into_any_element(),
    },
];

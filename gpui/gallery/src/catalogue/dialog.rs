use gpui::IntoElement;

use crate::components::dialog::dialog_01::Dialog01;
use crate::components::dialog::dialog_02::Dialog02;
use crate::components::dialog::dialog_03::Dialog03;
use crate::components::dialog::dialog_04::Dialog04;
use crate::components::dialog::dialog_05::Dialog05;
use crate::components::dialog::dialog_06::Dialog06;
use crate::components::dialog::dialog_07::Dialog07;
use crate::components::dialog::dialog_08::Dialog08;
use crate::components::dialog::dialog_09::Dialog09;
use crate::components::dialog::dialog_10::Dialog10;
use crate::components::dialog::dialog_11::Dialog11;
use crate::components::dialog::dialog_12::Dialog12;
use crate::components::dialog::dialog_13::Dialog13;
use crate::components::dialog::dialog_14::Dialog14;
use crate::components::dialog::dialog_15::Dialog15;
use crate::components::dialog::dialog_16::Dialog16;
use crate::components::dialog::dialog_17::Dialog17;
use crate::components::dialog::dialog_18::Dialog18;
use crate::components::dialog::dialog_19::Dialog19;
use crate::components::dialog::dialog_20::Dialog20;
use crate::components::dialog::dialog_21::Dialog21;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "dialog-01",
        frame: Frame::Compact,
        draw: || Dialog01::new().into_any_element(),
    },
    Page {
        name: "dialog-02",
        frame: Frame::Compact,
        draw: || Dialog02::new().into_any_element(),
    },
    Page {
        name: "dialog-03",
        frame: Frame::Compact,
        draw: || Dialog03::new().into_any_element(),
    },
    Page {
        name: "dialog-04",
        frame: Frame::Compact,
        draw: || Dialog04::new().into_any_element(),
    },
    Page {
        name: "dialog-05",
        frame: Frame::Compact,
        draw: || Dialog05::new().into_any_element(),
    },
    Page {
        name: "dialog-06",
        frame: Frame::Compact,
        draw: || Dialog06::new().into_any_element(),
    },
    Page {
        name: "dialog-07",
        frame: Frame::Compact,
        draw: || Dialog07::new().into_any_element(),
    },
    Page {
        name: "dialog-08",
        frame: Frame::Compact,
        draw: || Dialog08::new().into_any_element(),
    },
    Page {
        name: "dialog-09",
        frame: Frame::Compact,
        draw: || Dialog09::new().into_any_element(),
    },
    Page {
        name: "dialog-10",
        frame: Frame::Compact,
        draw: || Dialog10::new().into_any_element(),
    },
    Page {
        name: "dialog-11",
        frame: Frame::Compact,
        draw: || Dialog11::new().into_any_element(),
    },
    Page {
        name: "dialog-12",
        frame: Frame::Compact,
        draw: || Dialog12::new().into_any_element(),
    },
    Page {
        name: "dialog-13",
        frame: Frame::Compact,
        draw: || Dialog13::new().into_any_element(),
    },
    Page {
        name: "dialog-14",
        frame: Frame::Compact,
        draw: || Dialog14::new().into_any_element(),
    },
    Page {
        name: "dialog-15",
        frame: Frame::Compact,
        draw: || Dialog15::new().into_any_element(),
    },
    Page {
        name: "dialog-16",
        frame: Frame::Compact,
        draw: || Dialog16::new().into_any_element(),
    },
    Page {
        name: "dialog-17",
        frame: Frame::Compact,
        draw: || Dialog17::new().into_any_element(),
    },
    Page {
        name: "dialog-18",
        frame: Frame::Compact,
        draw: || Dialog18::new().into_any_element(),
    },
    Page {
        name: "dialog-19",
        frame: Frame::Compact,
        draw: || Dialog19::new().into_any_element(),
    },
    Page {
        name: "dialog-20",
        frame: Frame::Compact,
        draw: || Dialog20::new().into_any_element(),
    },
    Page {
        name: "dialog-21",
        frame: Frame::Compact,
        draw: || Dialog21::new().into_any_element(),
    },
];

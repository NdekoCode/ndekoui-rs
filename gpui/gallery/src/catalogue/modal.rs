use gpui::IntoElement;

use crate::components::modal::modal_01::Modal01;
use crate::components::modal::modal_02::Modal02;
use crate::components::modal::modal_03::Modal03;
use crate::components::modal::modal_04::Modal04;
use crate::components::modal::modal_05::Modal05;
use crate::components::modal::modal_06::Modal06;
use crate::components::modal::modal_07::Modal07;
use crate::components::modal::modal_08::Modal08;
use crate::components::modal::modal_09::Modal09;
use crate::components::modal::modal_10::Modal10;
use crate::components::modal::modal_11::Modal11;
use crate::components::modal::modal_12::Modal12;
use crate::components::modal::modal_13::Modal13;
use crate::components::modal::modal_14::Modal14;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "modal-01",
        frame: Frame::Full,
        draw: || Modal01::new().into_any_element(),
    },
    Page {
        name: "modal-02",
        frame: Frame::Full,
        draw: || Modal02::new().into_any_element(),
    },
    Page {
        name: "modal-03",
        frame: Frame::Full,
        draw: || Modal03::new().into_any_element(),
    },
    Page {
        name: "modal-04",
        frame: Frame::Full,
        draw: || Modal04::new().into_any_element(),
    },
    Page {
        name: "modal-05",
        frame: Frame::Full,
        draw: || Modal05::new().into_any_element(),
    },
    Page {
        name: "modal-06",
        frame: Frame::Full,
        draw: || Modal06::new().into_any_element(),
    },
    Page {
        name: "modal-07",
        frame: Frame::Full,
        draw: || Modal07::new().into_any_element(),
    },
    Page {
        name: "modal-08",
        frame: Frame::Full,
        draw: || Modal08::new().into_any_element(),
    },
    Page {
        name: "modal-09",
        frame: Frame::Full,
        draw: || Modal09::new().into_any_element(),
    },
    Page {
        name: "modal-10",
        frame: Frame::Full,
        draw: || Modal10::new().into_any_element(),
    },
    Page {
        name: "modal-11",
        frame: Frame::Full,
        draw: || Modal11::new().into_any_element(),
    },
    Page {
        name: "modal-12",
        frame: Frame::Full,
        draw: || Modal12::new().into_any_element(),
    },
    Page {
        name: "modal-13",
        frame: Frame::Full,
        draw: || Modal13::new().into_any_element(),
    },
    Page {
        name: "modal-14",
        frame: Frame::Full,
        draw: || Modal14::new().into_any_element(),
    },
];

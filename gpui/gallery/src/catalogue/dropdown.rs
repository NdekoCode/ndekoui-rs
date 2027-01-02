use gpui::IntoElement;

use crate::components::dropdown::dropdown_01::Dropdown01;
use crate::components::dropdown::dropdown_02::Dropdown02;
use crate::components::dropdown::dropdown_03::Dropdown03;
use crate::components::dropdown::dropdown_04::Dropdown04;
use crate::components::dropdown::dropdown_05::Dropdown05;
use crate::components::dropdown::dropdown_06::Dropdown06;
use crate::components::dropdown::dropdown_07::Dropdown07;
use crate::components::dropdown::dropdown_08::Dropdown08;
use crate::components::dropdown::dropdown_09::Dropdown09;
use crate::components::dropdown::dropdown_10::Dropdown10;
use crate::components::dropdown::dropdown_11::Dropdown11;
use crate::components::dropdown::dropdown_12::Dropdown12;
use crate::components::dropdown::dropdown_13::Dropdown13;
use crate::components::dropdown::dropdown_14::Dropdown14;
use crate::components::dropdown::dropdown_15::Dropdown15;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "dropdown-01",
        frame: Frame::Compact,
        draw: || Dropdown01::new().into_any_element(),
    },
    Page {
        name: "dropdown-02",
        frame: Frame::Compact,
        draw: || Dropdown02::new().into_any_element(),
    },
    Page {
        name: "dropdown-03",
        frame: Frame::Compact,
        draw: || Dropdown03::new().into_any_element(),
    },
    Page {
        name: "dropdown-04",
        frame: Frame::Compact,
        draw: || Dropdown04::new().into_any_element(),
    },
    Page {
        name: "dropdown-05",
        frame: Frame::Compact,
        draw: || Dropdown05::new().into_any_element(),
    },
    Page {
        name: "dropdown-06",
        frame: Frame::Compact,
        draw: || Dropdown06::new().into_any_element(),
    },
    Page {
        name: "dropdown-07",
        frame: Frame::Compact,
        draw: || Dropdown07::new().into_any_element(),
    },
    Page {
        name: "dropdown-08",
        frame: Frame::Compact,
        draw: || Dropdown08::new().into_any_element(),
    },
    Page {
        name: "dropdown-09",
        frame: Frame::Compact,
        draw: || Dropdown09::new().into_any_element(),
    },
    Page {
        name: "dropdown-10",
        frame: Frame::Compact,
        draw: || Dropdown10::new().into_any_element(),
    },
    Page {
        name: "dropdown-11",
        frame: Frame::Compact,
        draw: || Dropdown11::new().into_any_element(),
    },
    Page {
        name: "dropdown-12",
        frame: Frame::Compact,
        draw: || Dropdown12::new().into_any_element(),
    },
    Page {
        name: "dropdown-13",
        frame: Frame::Compact,
        draw: || Dropdown13::new().into_any_element(),
    },
    Page {
        name: "dropdown-14",
        frame: Frame::Compact,
        draw: || Dropdown14::new().into_any_element(),
    },
    Page {
        name: "dropdown-15",
        frame: Frame::Compact,
        draw: || Dropdown15::new().into_any_element(),
    },
];

use gpui::IntoElement;

use crate::components::navbar::navbar_01::Navbar01;
use crate::components::navbar::navbar_02::Navbar02;
use crate::components::navbar::navbar_03::Navbar03;
use crate::components::navbar::navbar_04::Navbar04;
use crate::components::navbar::navbar_05::Navbar05;
use crate::components::navbar::navbar_06::Navbar06;
use crate::components::navbar::navbar_07::Navbar07;
use crate::components::navbar::navbar_08::Navbar08;
use crate::components::navbar::navbar_09::Navbar09;
use crate::components::navbar::navbar_10::Navbar10;
use crate::components::navbar::navbar_11::Navbar11;
use crate::components::navbar::navbar_12::Navbar12;
use crate::components::navbar::navbar_13::Navbar13;
use crate::components::navbar::navbar_14::Navbar14;
use crate::components::navbar::navbar_15::Navbar15;
use crate::components::navbar::navbar_16::Navbar16;
use crate::components::navbar::navbar_17::Navbar17;
use crate::components::navbar::navbar_18::Navbar18;
use crate::components::navbar::navbar_19::Navbar19;
use crate::components::navbar::navbar_20::Navbar20;
use crate::components::navbar::navbar_21::Navbar21;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "navbar-01",
        frame: Frame::Full,
        draw: || Navbar01::new().into_any_element(),
    },
    Page {
        name: "navbar-02",
        frame: Frame::Full,
        draw: || Navbar02::new().into_any_element(),
    },
    Page {
        name: "navbar-03",
        frame: Frame::Full,
        draw: || Navbar03::new().into_any_element(),
    },
    Page {
        name: "navbar-04",
        frame: Frame::Full,
        draw: || Navbar04::new().into_any_element(),
    },
    Page {
        name: "navbar-05",
        frame: Frame::Full,
        draw: || Navbar05::new().into_any_element(),
    },
    Page {
        name: "navbar-06",
        frame: Frame::Full,
        draw: || Navbar06::new().into_any_element(),
    },
    Page {
        name: "navbar-07",
        frame: Frame::Full,
        draw: || Navbar07::new().into_any_element(),
    },
    Page {
        name: "navbar-08",
        frame: Frame::Full,
        draw: || Navbar08::new().into_any_element(),
    },
    Page {
        name: "navbar-09",
        frame: Frame::Full,
        draw: || Navbar09::new().into_any_element(),
    },
    Page {
        name: "navbar-10",
        frame: Frame::Full,
        draw: || Navbar10::new().into_any_element(),
    },
    Page {
        name: "navbar-11",
        frame: Frame::Full,
        draw: || Navbar11::new().into_any_element(),
    },
    Page {
        name: "navbar-12",
        frame: Frame::Full,
        draw: || Navbar12::new().into_any_element(),
    },
    Page {
        name: "navbar-13",
        frame: Frame::Full,
        draw: || Navbar13::new().into_any_element(),
    },
    Page {
        name: "navbar-14",
        frame: Frame::Full,
        draw: || Navbar14::new().into_any_element(),
    },
    Page {
        name: "navbar-15",
        frame: Frame::Full,
        draw: || Navbar15::new().into_any_element(),
    },
    Page {
        name: "navbar-16",
        frame: Frame::Full,
        draw: || Navbar16::new().into_any_element(),
    },
    Page {
        name: "navbar-17",
        frame: Frame::Full,
        draw: || Navbar17::new().into_any_element(),
    },
    Page {
        name: "navbar-18",
        frame: Frame::Full,
        draw: || Navbar18::new().into_any_element(),
    },
    Page {
        name: "navbar-19",
        frame: Frame::Full,
        draw: || Navbar19::new().into_any_element(),
    },
    Page {
        name: "navbar-20",
        frame: Frame::Full,
        draw: || Navbar20::new().into_any_element(),
    },
    Page {
        name: "navbar-21",
        frame: Frame::Full,
        draw: || Navbar21::new().into_any_element(),
    },
];

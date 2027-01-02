use gpui::IntoElement;

use crate::components::blocks::auth_01::Auth01;
use crate::components::blocks::auth_02::Auth02;
use crate::components::blocks::auth_03::Auth03;
use crate::components::blocks::auth_04::Auth04;
use crate::components::blocks::auth_05::Auth05;
use crate::components::blocks::auth_06::Auth06;
use crate::components::blocks::auth_07::Auth07;
use crate::components::blocks::auth_08::Auth08;
use crate::components::blocks::auth_09::Auth09;
use crate::components::blocks::auth_10::Auth10;
use crate::components::blocks::auth_11::Auth11;
use crate::components::blocks::auth_12::Auth12;
use crate::components::blocks::auth_13::Auth13;
use crate::components::blocks::auth_14::Auth14;
use crate::components::blocks::auth_15::Auth15;
use crate::components::blocks::auth_16::Auth16;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "auth-01",
        frame: Frame::Page,
        draw: || Auth01::new().into_any_element(),
    },
    Page {
        name: "auth-02",
        frame: Frame::Page,
        draw: || Auth02::new().into_any_element(),
    },
    Page {
        name: "auth-03",
        frame: Frame::Page,
        draw: || Auth03::new().into_any_element(),
    },
    Page {
        name: "auth-04",
        frame: Frame::Page,
        draw: || Auth04::new().into_any_element(),
    },
    Page {
        name: "auth-05",
        frame: Frame::Page,
        draw: || Auth05::new().into_any_element(),
    },
    Page {
        name: "auth-06",
        frame: Frame::Page,
        draw: || Auth06::new().into_any_element(),
    },
    Page {
        name: "auth-07",
        frame: Frame::Page,
        draw: || Auth07::new().into_any_element(),
    },
    Page {
        name: "auth-08",
        frame: Frame::Page,
        draw: || Auth08::new().into_any_element(),
    },
    Page {
        name: "auth-09",
        frame: Frame::Page,
        draw: || Auth09::new().into_any_element(),
    },
    Page {
        name: "auth-10",
        frame: Frame::Page,
        draw: || Auth10::new().into_any_element(),
    },
    Page {
        name: "auth-11",
        frame: Frame::Page,
        draw: || Auth11::new().into_any_element(),
    },
    Page {
        name: "auth-12",
        frame: Frame::Page,
        draw: || Auth12::new().into_any_element(),
    },
    Page {
        name: "auth-13",
        frame: Frame::Page,
        draw: || Auth13::new().into_any_element(),
    },
    Page {
        name: "auth-14",
        frame: Frame::Page,
        draw: || Auth14::new().into_any_element(),
    },
    Page {
        name: "auth-15",
        frame: Frame::Page,
        draw: || Auth15::new().into_any_element(),
    },
    Page {
        name: "auth-16",
        frame: Frame::Page,
        draw: || Auth16::new().into_any_element(),
    },
];

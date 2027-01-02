use gpui::IntoElement;

use crate::components::templates::app_01::App01;
use crate::components::templates::app_02::App02;
use crate::components::templates::app_03::App03;
use crate::components::templates::app_04::App04;
use crate::components::templates::app_05::App05;
use crate::components::templates::app_06::App06;
use crate::components::templates::app_07::App07;
use crate::components::templates::app_08::App08;
use crate::components::templates::app_09::App09;
use crate::components::templates::app_10::App10;
use crate::components::templates::app_11::App11;
use crate::components::templates::app_12::App12;
use crate::components::templates::app_13::App13;
use crate::components::templates::app_14::App14;
use crate::components::templates::app_15::App15;
use crate::components::templates::app_16::App16;
use crate::components::templates::app_17::App17;
use crate::components::templates::app_18::App18;
use crate::components::templates::app_19::App19;
use crate::components::templates::app_20::App20;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "app-01",
        frame: Frame::Page,
        draw: || App01::new().into_any_element(),
    },
    Page {
        name: "app-02",
        frame: Frame::Page,
        draw: || App02::new().into_any_element(),
    },
    Page {
        name: "app-03",
        frame: Frame::Page,
        draw: || App03::new().into_any_element(),
    },
    Page {
        name: "app-04",
        frame: Frame::Page,
        draw: || App04::new().into_any_element(),
    },
    Page {
        name: "app-05",
        frame: Frame::Page,
        draw: || App05::new().into_any_element(),
    },
    Page {
        name: "app-06",
        frame: Frame::Page,
        draw: || App06::new().into_any_element(),
    },
    Page {
        name: "app-07",
        frame: Frame::Page,
        draw: || App07::new().into_any_element(),
    },
    Page {
        name: "app-08",
        frame: Frame::Page,
        draw: || App08::new().into_any_element(),
    },
    Page {
        name: "app-09",
        frame: Frame::Page,
        draw: || App09::new().into_any_element(),
    },
    Page {
        name: "app-10",
        frame: Frame::Page,
        draw: || App10::new().into_any_element(),
    },
    Page {
        name: "app-11",
        frame: Frame::Page,
        draw: || App11::new().into_any_element(),
    },
    Page {
        name: "app-12",
        frame: Frame::Page,
        draw: || App12::new().into_any_element(),
    },
    Page {
        name: "app-13",
        frame: Frame::Page,
        draw: || App13::new().into_any_element(),
    },
    Page {
        name: "app-14",
        frame: Frame::Page,
        draw: || App14::new().into_any_element(),
    },
    Page {
        name: "app-15",
        frame: Frame::Page,
        draw: || App15::new().into_any_element(),
    },
    Page {
        name: "app-16",
        frame: Frame::Page,
        draw: || App16::new().into_any_element(),
    },
    Page {
        name: "app-17",
        frame: Frame::Page,
        draw: || App17::new().into_any_element(),
    },
    Page {
        name: "app-18",
        frame: Frame::Page,
        draw: || App18::new().into_any_element(),
    },
    Page {
        name: "app-19",
        frame: Frame::Page,
        draw: || App19::new().into_any_element(),
    },
    Page {
        name: "app-20",
        frame: Frame::Page,
        draw: || App20::new().into_any_element(),
    },
];

use gpui::IntoElement;

use crate::components::alert::alert_01::Alert01;
use crate::components::alert::alert_02::Alert02;
use crate::components::alert::alert_03::Alert03;
use crate::components::alert::alert_04::Alert04;
use crate::components::alert::alert_05::Alert05;
use crate::components::alert::alert_06::Alert06;
use crate::components::alert::alert_07::Alert07;
use crate::components::alert::alert_08::Alert08;
use crate::components::alert::alert_09::Alert09;
use crate::components::alert::alert_10::Alert10;
use crate::components::alert::alert_11::Alert11;
use crate::components::alert::alert_12::Alert12;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "alert-01",
        frame: Frame::Wide,
        draw: || Alert01::new().into_any_element(),
    },
    Page {
        name: "alert-02",
        frame: Frame::Wide,
        draw: || Alert02::new().into_any_element(),
    },
    Page {
        name: "alert-03",
        frame: Frame::Wide,
        draw: || Alert03::new().into_any_element(),
    },
    Page {
        name: "alert-04",
        frame: Frame::Wide,
        draw: || Alert04::new().into_any_element(),
    },
    Page {
        name: "alert-05",
        frame: Frame::Wide,
        draw: || Alert05::new().into_any_element(),
    },
    Page {
        name: "alert-06",
        frame: Frame::Wide,
        draw: || Alert06::new().into_any_element(),
    },
    Page {
        name: "alert-07",
        frame: Frame::Wide,
        draw: || Alert07::new().into_any_element(),
    },
    Page {
        name: "alert-08",
        frame: Frame::Wide,
        draw: || Alert08::new().into_any_element(),
    },
    Page {
        name: "alert-09",
        frame: Frame::Wide,
        draw: || Alert09::new().into_any_element(),
    },
    Page {
        name: "alert-10",
        frame: Frame::Wide,
        draw: || Alert10::new().into_any_element(),
    },
    Page {
        name: "alert-11",
        frame: Frame::Wide,
        draw: || Alert11::new().into_any_element(),
    },
    Page {
        name: "alert-12",
        frame: Frame::Wide,
        draw: || Alert12::new().into_any_element(),
    },
];

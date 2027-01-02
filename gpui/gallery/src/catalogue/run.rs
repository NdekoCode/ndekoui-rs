use gpui::IntoElement;

use crate::components::run::run_01::Run01;
use crate::components::run::run_02::Run02;
use crate::components::run::run_03::Run03;
use crate::components::run::run_04::Run04;
use crate::components::run::run_05::Run05;
use crate::components::run::run_06::Run06;
use crate::components::run::run_07::Run07;
use crate::components::run::run_08::Run08;
use crate::components::run::run_09::Run09;
use crate::components::run::run_10::Run10;
use crate::components::run::run_11::Run11;
use crate::components::run::run_12::Run12;
use crate::components::run::run_13::Run13;
use crate::components::run::run_14::Run14;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "run-01",
        frame: Frame::Wide,
        draw: || Run01::new().into_any_element(),
    },
    Page {
        name: "run-03",
        frame: Frame::Wide,
        draw: || Run03::new().into_any_element(),
    },
    Page {
        name: "run-02",
        frame: Frame::Full,
        draw: || Run02::new().into_any_element(),
    },
    Page {
        name: "run-05",
        frame: Frame::Wide,
        draw: || Run05::new().into_any_element(),
    },
    Page {
        name: "run-06",
        frame: Frame::Wide,
        draw: || Run06::new().into_any_element(),
    },
    Page {
        name: "run-04",
        frame: Frame::Full,
        draw: || Run04::new().into_any_element(),
    },
    Page {
        name: "run-07",
        frame: Frame::Wide,
        draw: || Run07::new().into_any_element(),
    },
    Page {
        name: "run-08",
        frame: Frame::Wide,
        draw: || Run08::new().into_any_element(),
    },
    Page {
        name: "run-09",
        frame: Frame::Wide,
        draw: || Run09::new().into_any_element(),
    },
    Page {
        name: "run-10",
        frame: Frame::Wide,
        draw: || Run10::new().into_any_element(),
    },
    Page {
        name: "run-11",
        frame: Frame::Wide,
        draw: || Run11::new().into_any_element(),
    },
    Page {
        name: "run-12",
        frame: Frame::Wide,
        draw: || Run12::new().into_any_element(),
    },
    Page {
        name: "run-13",
        frame: Frame::Wide,
        draw: || Run13::new().into_any_element(),
    },
    Page {
        name: "run-14",
        frame: Frame::Wide,
        draw: || Run14::new().into_any_element(),
    },
];

use gpui::IntoElement;

use crate::components::chart::chart_01::Chart01;
use crate::components::chart::chart_02::Chart02;
use crate::components::chart::chart_03::Chart03;
use crate::components::chart::chart_04::Chart04;
use crate::components::chart::chart_05::Chart05;
use crate::components::chart::chart_06::Chart06;
use crate::components::chart::chart_07::Chart07;
use crate::components::chart::chart_08::Chart08;
use crate::components::chart::chart_09::Chart09;
use crate::components::chart::chart_10::Chart10;
use crate::components::chart::chart_11::Chart11;
use crate::components::chart::chart_12::Chart12;
use crate::components::chart::chart_13::Chart13;
use crate::components::chart::chart_14::Chart14;
use crate::components::chart::chart_15::Chart15;
use crate::components::chart::chart_16::Chart16;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "chart-01",
        frame: Frame::Wide,
        draw: || Chart01::new().into_any_element(),
    },
    Page {
        name: "chart-02",
        frame: Frame::Wide,
        draw: || Chart02::new().into_any_element(),
    },
    Page {
        name: "chart-03",
        frame: Frame::Wide,
        draw: || Chart03::new().into_any_element(),
    },
    Page {
        name: "chart-04",
        frame: Frame::Wide,
        draw: || Chart04::new().into_any_element(),
    },
    Page {
        name: "chart-05",
        frame: Frame::Wide,
        draw: || Chart05::new().into_any_element(),
    },
    Page {
        name: "chart-06",
        frame: Frame::Compact,
        draw: || Chart06::new().into_any_element(),
    },
    Page {
        name: "chart-07",
        frame: Frame::Wide,
        draw: || Chart07::new().into_any_element(),
    },
    Page {
        name: "chart-08",
        frame: Frame::Compact,
        draw: || Chart08::new().into_any_element(),
    },
    Page {
        name: "chart-09",
        frame: Frame::Wide,
        draw: || Chart09::new().into_any_element(),
    },
    Page {
        name: "chart-10",
        frame: Frame::Wide,
        draw: || Chart10::new().into_any_element(),
    },
    Page {
        name: "chart-11",
        frame: Frame::Wide,
        draw: || Chart11::new().into_any_element(),
    },
    Page {
        name: "chart-12",
        frame: Frame::Compact,
        draw: || Chart12::new().into_any_element(),
    },
    Page {
        name: "chart-13",
        frame: Frame::Wide,
        draw: || Chart13::new().into_any_element(),
    },
    Page {
        name: "chart-14",
        frame: Frame::Wide,
        draw: || Chart14::new().into_any_element(),
    },
    Page {
        name: "chart-15",
        frame: Frame::Wide,
        draw: || Chart15::new().into_any_element(),
    },
    Page {
        name: "chart-16",
        frame: Frame::Wide,
        draw: || Chart16::new().into_any_element(),
    },
];

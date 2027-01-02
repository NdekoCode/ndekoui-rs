use gpui::IntoElement;

use crate::components::table::table_01::Table01;
use crate::components::table::table_02::Table02;
use crate::components::table::table_03::Table03;
use crate::components::table::table_04::Table04;
use crate::components::table::table_05::Table05;
use crate::components::table::table_06::Table06;
use crate::components::table::table_07::Table07;
use crate::components::table::table_08::Table08;
use crate::components::table::table_09::Table09;
use crate::components::table::table_10::Table10;
use crate::components::table::table_11::Table11;
use crate::components::table::table_12::Table12;
use crate::components::table::table_13::Table13;
use crate::components::table::table_14::Table14;
use crate::components::table::table_15::Table15;
use crate::components::table::table_16::Table16;
use crate::components::table::table_17::Table17;
use crate::components::table::table_18::Table18;
use crate::components::table::table_19::Table19;
use crate::components::table::table_20::Table20;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "table-01",
        frame: Frame::Full,
        draw: || Table01::new().into_any_element(),
    },
    Page {
        name: "table-02",
        frame: Frame::Full,
        draw: || Table02::new().into_any_element(),
    },
    Page {
        name: "table-03",
        frame: Frame::Full,
        draw: || Table03::new().into_any_element(),
    },
    Page {
        name: "table-04",
        frame: Frame::Full,
        draw: || Table04::new().into_any_element(),
    },
    Page {
        name: "table-05",
        frame: Frame::Full,
        draw: || Table05::new().into_any_element(),
    },
    Page {
        name: "table-06",
        frame: Frame::Full,
        draw: || Table06::new().into_any_element(),
    },
    Page {
        name: "table-07",
        frame: Frame::Full,
        draw: || Table07::new().into_any_element(),
    },
    Page {
        name: "table-08",
        frame: Frame::Full,
        draw: || Table08::new().into_any_element(),
    },
    Page {
        name: "table-09",
        frame: Frame::Full,
        draw: || Table09::new().into_any_element(),
    },
    Page {
        name: "table-10",
        frame: Frame::Full,
        draw: || Table10::new().into_any_element(),
    },
    Page {
        name: "table-11",
        frame: Frame::Full,
        draw: || Table11::new().into_any_element(),
    },
    Page {
        name: "table-12",
        frame: Frame::Full,
        draw: || Table12::new().into_any_element(),
    },
    Page {
        name: "table-13",
        frame: Frame::Full,
        draw: || Table13::new().into_any_element(),
    },
    Page {
        name: "table-14",
        frame: Frame::Full,
        draw: || Table14::new().into_any_element(),
    },
    Page {
        name: "table-15",
        frame: Frame::Full,
        draw: || Table15::new().into_any_element(),
    },
    Page {
        name: "table-16",
        frame: Frame::Full,
        draw: || Table16::new().into_any_element(),
    },
    Page {
        name: "table-17",
        frame: Frame::Full,
        draw: || Table17::new().into_any_element(),
    },
    Page {
        name: "table-18",
        frame: Frame::Full,
        draw: || Table18::new().into_any_element(),
    },
    Page {
        name: "table-19",
        frame: Frame::Full,
        draw: || Table19::new().into_any_element(),
    },
    Page {
        name: "table-20",
        frame: Frame::Full,
        draw: || Table20::new().into_any_element(),
    },
];

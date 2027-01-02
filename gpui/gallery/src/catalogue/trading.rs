use gpui::IntoElement;

use crate::components::trading::trading_01::Trading01;
use crate::components::trading::trading_02::Trading02;
use crate::components::trading::trading_03::Trading03;
use crate::components::trading::trading_04::Trading04;
use crate::components::trading::trading_05::Trading05;
use crate::components::trading::trading_06::Trading06;
use crate::components::trading::trading_07::Trading07;
use crate::components::trading::trading_08::Trading08;
use crate::components::trading::trading_09::Trading09;
use crate::components::trading::trading_10::Trading10;
use crate::components::trading::trading_11::Trading11;
use crate::components::trading::trading_12::Trading12;
use crate::components::trading::trading_13::Trading13;
use crate::components::trading::trading_14::Trading14;
use crate::components::trading::trading_15::Trading15;
use crate::components::trading::trading_16::Trading16;
use crate::components::trading::trading_17::Trading17;
use crate::components::trading::trading_18::Trading18;
use crate::components::trading::trading_19::Trading19;
use crate::components::trading::trading_20::Trading20;
use crate::components::trading::trading_21::Trading21;
use crate::components::trading::trading_22::Trading22;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "trading-01",
        frame: Frame::Compact,
        draw: || Trading01::new().into_any_element(),
    },
    Page {
        name: "trading-02",
        frame: Frame::Full,
        draw: || Trading02::new().into_any_element(),
    },
    Page {
        name: "trading-03",
        frame: Frame::Compact,
        draw: || Trading03::new().into_any_element(),
    },
    Page {
        name: "trading-04",
        frame: Frame::Compact,
        draw: || Trading04::new().into_any_element(),
    },
    Page {
        name: "trading-05",
        frame: Frame::Compact,
        draw: || Trading05::new().into_any_element(),
    },
    Page {
        name: "trading-06",
        frame: Frame::Full,
        draw: || Trading06::new().into_any_element(),
    },
    Page {
        name: "trading-07",
        frame: Frame::Compact,
        draw: || Trading07::new().into_any_element(),
    },
    Page {
        name: "trading-08",
        frame: Frame::Compact,
        draw: || Trading08::new().into_any_element(),
    },
    Page {
        name: "trading-09",
        frame: Frame::Wide,
        draw: || Trading09::new().into_any_element(),
    },
    Page {
        name: "trading-10",
        frame: Frame::Compact,
        draw: || Trading10::new().into_any_element(),
    },
    Page {
        name: "trading-11",
        frame: Frame::Full,
        draw: || Trading11::new().into_any_element(),
    },
    Page {
        name: "trading-12",
        frame: Frame::Compact,
        draw: || Trading12::new().into_any_element(),
    },
    Page {
        name: "trading-13",
        frame: Frame::Compact,
        draw: || Trading13::new().into_any_element(),
    },
    Page {
        name: "trading-14",
        frame: Frame::Wide,
        draw: || Trading14::new().into_any_element(),
    },
    Page {
        name: "trading-15",
        frame: Frame::Wide,
        draw: || Trading15::new().into_any_element(),
    },
    Page {
        name: "trading-16",
        frame: Frame::Wide,
        draw: || Trading16::new().into_any_element(),
    },
    Page {
        name: "trading-17",
        frame: Frame::Wide,
        draw: || Trading17::new().into_any_element(),
    },
    Page {
        name: "trading-18",
        frame: Frame::Wide,
        draw: || Trading18::new().into_any_element(),
    },
    Page {
        name: "trading-19",
        frame: Frame::Full,
        draw: || Trading19::new().into_any_element(),
    },
    Page {
        name: "trading-20",
        frame: Frame::Compact,
        draw: || Trading20::new().into_any_element(),
    },
    Page {
        name: "trading-21",
        frame: Frame::Full,
        draw: || Trading21::new().into_any_element(),
    },
    Page {
        name: "trading-22",
        frame: Frame::Compact,
        draw: || Trading22::new().into_any_element(),
    },
];

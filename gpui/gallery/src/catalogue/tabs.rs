use gpui::IntoElement;

use crate::components::tabs::tabs_01::Tabs01;
use crate::components::tabs::tabs_02::Tabs02;
use crate::components::tabs::tabs_03::Tabs03;
use crate::components::tabs::tabs_04::Tabs04;
use crate::components::tabs::tabs_05::Tabs05;
use crate::components::tabs::tabs_06::Tabs06;
use crate::components::tabs::tabs_07::Tabs07;
use crate::components::tabs::tabs_08::Tabs08;
use crate::components::tabs::tabs_09::Tabs09;
use crate::components::tabs::tabs_10::Tabs10;
use crate::components::tabs::tabs_11::Tabs11;
use crate::components::tabs::tabs_12::Tabs12;
use crate::components::tabs::tabs_13::Tabs13;
use crate::components::tabs::tabs_14::Tabs14;
use crate::components::tabs::tabs_15::Tabs15;
use crate::components::tabs::tabs_16::Tabs16;
use crate::components::tabs::tabs_17::Tabs17;
use crate::components::tabs::tabs_18::Tabs18;
use crate::components::tabs::tabs_19::Tabs19;
use crate::components::tabs::tabs_20::Tabs20;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "tabs-01",
        frame: Frame::Wide,
        draw: || Tabs01::new().into_any_element(),
    },
    Page {
        name: "tabs-02",
        frame: Frame::Wide,
        draw: || Tabs02::new().into_any_element(),
    },
    Page {
        name: "tabs-03",
        frame: Frame::Wide,
        draw: || Tabs03::new().into_any_element(),
    },
    Page {
        name: "tabs-04",
        frame: Frame::Wide,
        draw: || Tabs04::new().into_any_element(),
    },
    Page {
        name: "tabs-05",
        frame: Frame::Wide,
        draw: || Tabs05::new().into_any_element(),
    },
    Page {
        name: "tabs-06",
        frame: Frame::Wide,
        draw: || Tabs06::new().into_any_element(),
    },
    Page {
        name: "tabs-07",
        frame: Frame::Wide,
        draw: || Tabs07::new().into_any_element(),
    },
    Page {
        name: "tabs-08",
        frame: Frame::Wide,
        draw: || Tabs08::new().into_any_element(),
    },
    Page {
        name: "tabs-09",
        frame: Frame::Wide,
        draw: || Tabs09::new().into_any_element(),
    },
    Page {
        name: "tabs-10",
        frame: Frame::Wide,
        draw: || Tabs10::new().into_any_element(),
    },
    Page {
        name: "tabs-11",
        frame: Frame::Wide,
        draw: || Tabs11::new().into_any_element(),
    },
    Page {
        name: "tabs-12",
        frame: Frame::Wide,
        draw: || Tabs12::new().into_any_element(),
    },
    Page {
        name: "tabs-13",
        frame: Frame::Wide,
        draw: || Tabs13::new().into_any_element(),
    },
    Page {
        name: "tabs-14",
        frame: Frame::Wide,
        draw: || Tabs14::new().into_any_element(),
    },
    Page {
        name: "tabs-15",
        frame: Frame::Wide,
        draw: || Tabs15::new().into_any_element(),
    },
    Page {
        name: "tabs-16",
        frame: Frame::Wide,
        draw: || Tabs16::new().into_any_element(),
    },
    Page {
        name: "tabs-17",
        frame: Frame::Wide,
        draw: || Tabs17::new().into_any_element(),
    },
    Page {
        name: "tabs-18",
        frame: Frame::Wide,
        draw: || Tabs18::new().into_any_element(),
    },
    Page {
        name: "tabs-19",
        frame: Frame::Wide,
        draw: || Tabs19::new().into_any_element(),
    },
    Page {
        name: "tabs-20",
        frame: Frame::Wide,
        draw: || Tabs20::new().into_any_element(),
    },
];

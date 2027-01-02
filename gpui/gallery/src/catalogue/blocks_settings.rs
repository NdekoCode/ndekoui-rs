use gpui::IntoElement;

use crate::components::blocks::settings_01::Settings01;
use crate::components::blocks::settings_02::Settings02;
use crate::components::blocks::settings_03::Settings03;
use crate::components::blocks::settings_04::Settings04;
use crate::components::blocks::settings_05::Settings05;
use crate::components::blocks::settings_06::Settings06;
use crate::components::blocks::settings_07::Settings07;
use crate::components::blocks::settings_08::Settings08;
use crate::components::blocks::settings_09::Settings09;
use crate::components::blocks::settings_10::Settings10;
use crate::components::blocks::settings_11::Settings11;
use crate::components::blocks::settings_12::Settings12;
use crate::components::blocks::settings_13::Settings13;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "settings-01",
        frame: Frame::Page,
        draw: || Settings01::new().into_any_element(),
    },
    Page {
        name: "settings-02",
        frame: Frame::Page,
        draw: || Settings02::new().into_any_element(),
    },
    Page {
        name: "settings-03",
        frame: Frame::Page,
        draw: || Settings03::new().into_any_element(),
    },
    Page {
        name: "settings-04",
        frame: Frame::Page,
        draw: || Settings04::new().into_any_element(),
    },
    Page {
        name: "settings-05",
        frame: Frame::Page,
        draw: || Settings05::new().into_any_element(),
    },
    Page {
        name: "settings-06",
        frame: Frame::Page,
        draw: || Settings06::new().into_any_element(),
    },
    Page {
        name: "settings-07",
        frame: Frame::Page,
        draw: || Settings07::new().into_any_element(),
    },
    Page {
        name: "settings-08",
        frame: Frame::Page,
        draw: || Settings08::new().into_any_element(),
    },
    Page {
        name: "settings-09",
        frame: Frame::Page,
        draw: || Settings09::new().into_any_element(),
    },
    Page {
        name: "settings-10",
        frame: Frame::Page,
        draw: || Settings10::new().into_any_element(),
    },
    Page {
        name: "settings-11",
        frame: Frame::Page,
        draw: || Settings11::new().into_any_element(),
    },
    Page {
        name: "settings-12",
        frame: Frame::Page,
        draw: || Settings12::new().into_any_element(),
    },
    Page {
        name: "settings-13",
        frame: Frame::Page,
        draw: || Settings13::new().into_any_element(),
    },
];

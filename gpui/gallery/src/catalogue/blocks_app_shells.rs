use gpui::IntoElement;

use crate::components::blocks::app_shells_01::AppShells01;
use crate::components::blocks::app_shells_02::AppShells02;
use crate::components::blocks::app_shells_03::AppShells03;
use crate::components::blocks::app_shells_04::AppShells04;
use crate::components::blocks::app_shells_05::AppShells05;
use crate::components::blocks::app_shells_06::AppShells06;
use crate::components::blocks::app_shells_07::AppShells07;
use crate::components::blocks::app_shells_08::AppShells08;
use crate::components::blocks::app_shells_09::AppShells09;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "app-shells-01",
        frame: Frame::Page,
        draw: || AppShells01::new().into_any_element(),
    },
    Page {
        name: "app-shells-02",
        frame: Frame::Page,
        draw: || AppShells02::new().into_any_element(),
    },
    Page {
        name: "app-shells-03",
        frame: Frame::Page,
        draw: || AppShells03::new().into_any_element(),
    },
    Page {
        name: "app-shells-04",
        frame: Frame::Page,
        draw: || AppShells04::new().into_any_element(),
    },
    Page {
        name: "app-shells-05",
        frame: Frame::Page,
        draw: || AppShells05::new().into_any_element(),
    },
    Page {
        name: "app-shells-06",
        frame: Frame::Page,
        draw: || AppShells06::new().into_any_element(),
    },
    Page {
        name: "app-shells-07",
        frame: Frame::Page,
        draw: || AppShells07::new().into_any_element(),
    },
    Page {
        name: "app-shells-08",
        frame: Frame::Page,
        draw: || AppShells08::new().into_any_element(),
    },
    Page {
        name: "app-shells-09",
        frame: Frame::Page,
        draw: || AppShells09::new().into_any_element(),
    },
];

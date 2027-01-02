use gpui::IntoElement;

use crate::components::sidebar::sidebar_01::Sidebar01;
use crate::components::sidebar::sidebar_02::Sidebar02;
use crate::components::sidebar::sidebar_03::Sidebar03;
use crate::components::sidebar::sidebar_04::Sidebar04;
use crate::components::sidebar::sidebar_05::Sidebar05;
use crate::components::sidebar::sidebar_06::Sidebar06;
use crate::components::sidebar::sidebar_07::Sidebar07;
use crate::components::sidebar::sidebar_08::Sidebar08;
use crate::components::sidebar::sidebar_09::Sidebar09;
use crate::components::sidebar::sidebar_10::Sidebar10;
use crate::components::sidebar::sidebar_11::Sidebar11;
use crate::components::sidebar::sidebar_12::Sidebar12;
use crate::components::sidebar::sidebar_13::Sidebar13;
use crate::components::sidebar::sidebar_14::Sidebar14;
use crate::components::sidebar::sidebar_15::Sidebar15;
use crate::components::sidebar::sidebar_16::Sidebar16;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "sidebar-01",
        frame: Frame::Wide,
        draw: || Sidebar01::new().into_any_element(),
    },
    Page {
        name: "sidebar-02",
        frame: Frame::Wide,
        draw: || Sidebar02::new().into_any_element(),
    },
    Page {
        name: "sidebar-03",
        frame: Frame::Wide,
        draw: || Sidebar03::new().into_any_element(),
    },
    Page {
        name: "sidebar-04",
        frame: Frame::Wide,
        draw: || Sidebar04::new().into_any_element(),
    },
    Page {
        name: "sidebar-05",
        frame: Frame::Wide,
        draw: || Sidebar05::new().into_any_element(),
    },
    Page {
        name: "sidebar-06",
        frame: Frame::Wide,
        draw: || Sidebar06::new().into_any_element(),
    },
    Page {
        name: "sidebar-07",
        frame: Frame::Wide,
        draw: || Sidebar07::new().into_any_element(),
    },
    Page {
        name: "sidebar-08",
        frame: Frame::Wide,
        draw: || Sidebar08::new().into_any_element(),
    },
    Page {
        name: "sidebar-09",
        frame: Frame::Wide,
        draw: || Sidebar09::new().into_any_element(),
    },
    Page {
        name: "sidebar-10",
        frame: Frame::Wide,
        draw: || Sidebar10::new().into_any_element(),
    },
    Page {
        name: "sidebar-11",
        frame: Frame::Wide,
        draw: || Sidebar11::new().into_any_element(),
    },
    Page {
        name: "sidebar-12",
        frame: Frame::Wide,
        draw: || Sidebar12::new().into_any_element(),
    },
    Page {
        name: "sidebar-13",
        frame: Frame::Wide,
        draw: || Sidebar13::new().into_any_element(),
    },
    Page {
        name: "sidebar-14",
        frame: Frame::Wide,
        draw: || Sidebar14::new().into_any_element(),
    },
    Page {
        name: "sidebar-15",
        frame: Frame::Wide,
        draw: || Sidebar15::new().into_any_element(),
    },
    Page {
        name: "sidebar-16",
        frame: Frame::Wide,
        draw: || Sidebar16::new().into_any_element(),
    },
];

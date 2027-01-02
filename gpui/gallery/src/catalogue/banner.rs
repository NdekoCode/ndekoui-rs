use gpui::IntoElement;

use crate::components::banner::banner_01::Banner01;
use crate::components::banner::banner_02::Banner02;
use crate::components::banner::banner_03::Banner03;
use crate::components::banner::banner_04::Banner04;
use crate::components::banner::banner_05::Banner05;
use crate::components::banner::banner_06::Banner06;
use crate::components::banner::banner_07::Banner07;
use crate::components::banner::banner_08::Banner08;
use crate::components::banner::banner_09::Banner09;
use crate::components::banner::banner_10::Banner10;
use crate::components::banner::banner_11::Banner11;
use crate::components::banner::banner_12::Banner12;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "banner-01",
        frame: Frame::Full,
        draw: || Banner01::new().into_any_element(),
    },
    Page {
        name: "banner-02",
        frame: Frame::Full,
        draw: || Banner02::new().into_any_element(),
    },
    Page {
        name: "banner-03",
        frame: Frame::Full,
        draw: || Banner03::new().into_any_element(),
    },
    Page {
        name: "banner-04",
        frame: Frame::Full,
        draw: || Banner04::new().into_any_element(),
    },
    Page {
        name: "banner-05",
        frame: Frame::Full,
        draw: || Banner05::new().into_any_element(),
    },
    Page {
        name: "banner-06",
        frame: Frame::Full,
        draw: || Banner06::new().into_any_element(),
    },
    Page {
        name: "banner-07",
        frame: Frame::Full,
        draw: || Banner07::new().into_any_element(),
    },
    Page {
        name: "banner-08",
        frame: Frame::Full,
        draw: || Banner08::new().into_any_element(),
    },
    Page {
        name: "banner-09",
        frame: Frame::Full,
        draw: || Banner09::new().into_any_element(),
    },
    Page {
        name: "banner-10",
        frame: Frame::Full,
        draw: || Banner10::new().into_any_element(),
    },
    Page {
        name: "banner-11",
        frame: Frame::Full,
        draw: || Banner11::new().into_any_element(),
    },
    Page {
        name: "banner-12",
        frame: Frame::Full,
        draw: || Banner12::new().into_any_element(),
    },
];

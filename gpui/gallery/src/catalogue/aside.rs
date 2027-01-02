use gpui::IntoElement;

use crate::components::aside::aside_01::Aside01;
use crate::components::aside::aside_02::Aside02;
use crate::components::aside::aside_03::Aside03;
use crate::components::aside::aside_04::Aside04;
use crate::components::aside::aside_05::Aside05;
use crate::components::aside::aside_06::Aside06;
use crate::components::aside::aside_07::Aside07;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "aside-01",
        frame: Frame::Wide,
        draw: || Aside01::new().into_any_element(),
    },
    Page {
        name: "aside-02",
        frame: Frame::Wide,
        draw: || Aside02::new().into_any_element(),
    },
    Page {
        name: "aside-03",
        frame: Frame::Wide,
        draw: || Aside03::new().into_any_element(),
    },
    Page {
        name: "aside-04",
        frame: Frame::Wide,
        draw: || Aside04::new().into_any_element(),
    },
    Page {
        name: "aside-05",
        frame: Frame::Wide,
        draw: || Aside05::new().into_any_element(),
    },
    Page {
        name: "aside-06",
        frame: Frame::Wide,
        draw: || Aside06::new().into_any_element(),
    },
    Page {
        name: "aside-07",
        frame: Frame::Wide,
        draw: || Aside07::new().into_any_element(),
    },
];

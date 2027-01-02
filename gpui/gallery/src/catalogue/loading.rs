use gpui::IntoElement;

use crate::components::loading::loading_01::Loading01;
use crate::components::loading::loading_02::Loading02;
use crate::components::loading::loading_03::Loading03;
use crate::components::loading::loading_04::Loading04;
use crate::components::loading::loading_05::Loading05;
use crate::components::loading::loading_06::Loading06;
use crate::components::loading::loading_07::Loading07;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "loading-01",
        frame: Frame::Wide,
        draw: || Loading01::new().into_any_element(),
    },
    Page {
        name: "loading-02",
        frame: Frame::Wide,
        draw: || Loading02::new().into_any_element(),
    },
    Page {
        name: "loading-03",
        frame: Frame::Wide,
        draw: || Loading03::new().into_any_element(),
    },
    Page {
        name: "loading-04",
        frame: Frame::Wide,
        draw: || Loading04::new().into_any_element(),
    },
    Page {
        name: "loading-05",
        frame: Frame::Wide,
        draw: || Loading05::new().into_any_element(),
    },
    Page {
        name: "loading-06",
        frame: Frame::Wide,
        draw: || Loading06::new().into_any_element(),
    },
    Page {
        name: "loading-07",
        frame: Frame::Wide,
        draw: || Loading07::new().into_any_element(),
    },
];

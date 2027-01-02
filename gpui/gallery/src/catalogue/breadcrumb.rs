use gpui::IntoElement;

use crate::components::breadcrumb::breadcrumb_01::Breadcrumb01;
use crate::components::breadcrumb::breadcrumb_02::Breadcrumb02;
use crate::components::breadcrumb::breadcrumb_03::Breadcrumb03;
use crate::components::breadcrumb::breadcrumb_04::Breadcrumb04;
use crate::components::breadcrumb::breadcrumb_05::Breadcrumb05;
use crate::components::breadcrumb::breadcrumb_06::Breadcrumb06;
use crate::components::breadcrumb::breadcrumb_07::Breadcrumb07;
use crate::components::breadcrumb::breadcrumb_08::Breadcrumb08;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "breadcrumb-01",
        frame: Frame::Wide,
        draw: || Breadcrumb01::new().into_any_element(),
    },
    Page {
        name: "breadcrumb-02",
        frame: Frame::Wide,
        draw: || Breadcrumb02::new().into_any_element(),
    },
    Page {
        name: "breadcrumb-03",
        frame: Frame::Wide,
        draw: || Breadcrumb03::new().into_any_element(),
    },
    Page {
        name: "breadcrumb-04",
        frame: Frame::Wide,
        draw: || Breadcrumb04::new().into_any_element(),
    },
    Page {
        name: "breadcrumb-05",
        frame: Frame::Wide,
        draw: || Breadcrumb05::new().into_any_element(),
    },
    Page {
        name: "breadcrumb-06",
        frame: Frame::Wide,
        draw: || Breadcrumb06::new().into_any_element(),
    },
    Page {
        name: "breadcrumb-07",
        frame: Frame::Wide,
        draw: || Breadcrumb07::new().into_any_element(),
    },
    Page {
        name: "breadcrumb-08",
        frame: Frame::Wide,
        draw: || Breadcrumb08::new().into_any_element(),
    },
];

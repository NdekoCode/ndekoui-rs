use gpui::IntoElement;

use crate::components::carousel::carousel_01::Carousel01;
use crate::components::carousel::carousel_02::Carousel02;
use crate::components::carousel::carousel_03::Carousel03;
use crate::components::carousel::carousel_04::Carousel04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "carousel-01",
        frame: Frame::Compact,
        draw: || Carousel01::new().into_any_element(),
    },
    Page {
        name: "carousel-02",
        frame: Frame::Compact,
        draw: || Carousel02::new().into_any_element(),
    },
    Page {
        name: "carousel-03",
        frame: Frame::Wide,
        draw: || Carousel03::new().into_any_element(),
    },
    Page {
        name: "carousel-04",
        frame: Frame::Compact,
        draw: || Carousel04::new().into_any_element(),
    },
];

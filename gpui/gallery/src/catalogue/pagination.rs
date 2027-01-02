use gpui::IntoElement;

use crate::components::pagination::pagination_01::Pagination01;
use crate::components::pagination::pagination_02::Pagination02;
use crate::components::pagination::pagination_03::Pagination03;
use crate::components::pagination::pagination_04::Pagination04;
use crate::components::pagination::pagination_05::Pagination05;
use crate::components::pagination::pagination_06::Pagination06;
use crate::components::pagination::pagination_07::Pagination07;
use crate::components::pagination::pagination_08::Pagination08;
use crate::components::pagination::pagination_09::Pagination09;
use crate::components::pagination::pagination_10::Pagination10;
use crate::components::pagination::pagination_11::Pagination11;
use crate::components::pagination::pagination_12::Pagination12;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "pagination-01",
        frame: Frame::Wide,
        draw: || Pagination01::new().into_any_element(),
    },
    Page {
        name: "pagination-02",
        frame: Frame::Wide,
        draw: || Pagination02::new().into_any_element(),
    },
    Page {
        name: "pagination-03",
        frame: Frame::Wide,
        draw: || Pagination03::new().into_any_element(),
    },
    Page {
        name: "pagination-04",
        frame: Frame::Wide,
        draw: || Pagination04::new().into_any_element(),
    },
    Page {
        name: "pagination-05",
        frame: Frame::Wide,
        draw: || Pagination05::new().into_any_element(),
    },
    Page {
        name: "pagination-06",
        frame: Frame::Wide,
        draw: || Pagination06::new().into_any_element(),
    },
    Page {
        name: "pagination-07",
        frame: Frame::Wide,
        draw: || Pagination07::new().into_any_element(),
    },
    Page {
        name: "pagination-08",
        frame: Frame::Wide,
        draw: || Pagination08::new().into_any_element(),
    },
    Page {
        name: "pagination-09",
        frame: Frame::Full,
        draw: || Pagination09::new().into_any_element(),
    },
    Page {
        name: "pagination-10",
        frame: Frame::Full,
        draw: || Pagination10::new().into_any_element(),
    },
    Page {
        name: "pagination-11",
        frame: Frame::Wide,
        draw: || Pagination11::new().into_any_element(),
    },
    Page {
        name: "pagination-12",
        frame: Frame::Wide,
        draw: || Pagination12::new().into_any_element(),
    },
];

use gpui::IntoElement;

use crate::components::query_builder::query_builder_01::QueryBuilder01;
use crate::components::query_builder::query_builder_02::QueryBuilder02;
use crate::components::query_builder::query_builder_03::QueryBuilder03;
use crate::components::query_builder::query_builder_04::QueryBuilder04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "query-builder-01",
        frame: Frame::Wide,
        draw: || QueryBuilder01::new().into_any_element(),
    },
    Page {
        name: "query-builder-02",
        frame: Frame::Wide,
        draw: || QueryBuilder02::new().into_any_element(),
    },
    Page {
        name: "query-builder-03",
        frame: Frame::Wide,
        draw: || QueryBuilder03::new().into_any_element(),
    },
    Page {
        name: "query-builder-04",
        frame: Frame::Full,
        draw: || QueryBuilder04::new().into_any_element(),
    },
];

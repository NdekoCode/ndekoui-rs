use gpui::IntoElement;

use crate::components::tags_input::tags_input_01::TagsInput01;
use crate::components::tags_input::tags_input_02::TagsInput02;
use crate::components::tags_input::tags_input_03::TagsInput03;
use crate::components::tags_input::tags_input_04::TagsInput04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "tags-input-01",
        frame: Frame::Wide,
        draw: || TagsInput01::new().into_any_element(),
    },
    Page {
        name: "tags-input-02",
        frame: Frame::Wide,
        draw: || TagsInput02::new().into_any_element(),
    },
    Page {
        name: "tags-input-03",
        frame: Frame::Wide,
        draw: || TagsInput03::new().into_any_element(),
    },
    Page {
        name: "tags-input-04",
        frame: Frame::Wide,
        draw: || TagsInput04::new().into_any_element(),
    },
];

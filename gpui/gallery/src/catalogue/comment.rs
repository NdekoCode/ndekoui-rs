use gpui::IntoElement;

use crate::components::comment::comment_01::Comment01;
use crate::components::comment::comment_02::Comment02;
use crate::components::comment::comment_03::Comment03;
use crate::components::comment::comment_04::Comment04;
use crate::components::comment::comment_05::Comment05;
use crate::components::comment::comment_06::Comment06;
use crate::components::comment::comment_07::Comment07;
use crate::components::comment::comment_08::Comment08;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "comment-01",
        frame: Frame::Wide,
        draw: || Comment01::new().into_any_element(),
    },
    Page {
        name: "comment-02",
        frame: Frame::Wide,
        draw: || Comment02::new().into_any_element(),
    },
    Page {
        name: "comment-03",
        frame: Frame::Wide,
        draw: || Comment03::new().into_any_element(),
    },
    Page {
        name: "comment-04",
        frame: Frame::Wide,
        draw: || Comment04::new().into_any_element(),
    },
    Page {
        name: "comment-05",
        frame: Frame::Wide,
        draw: || Comment05::new().into_any_element(),
    },
    Page {
        name: "comment-06",
        frame: Frame::Wide,
        draw: || Comment06::new().into_any_element(),
    },
    Page {
        name: "comment-07",
        frame: Frame::Wide,
        draw: || Comment07::new().into_any_element(),
    },
    Page {
        name: "comment-08",
        frame: Frame::Wide,
        draw: || Comment08::new().into_any_element(),
    },
];

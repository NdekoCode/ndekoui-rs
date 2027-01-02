use gpui::IntoElement;

use crate::components::blocks::chat_01::Chat01;
use crate::components::blocks::chat_02::Chat02;
use crate::components::blocks::chat_03::Chat03;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "chat-01",
        frame: Frame::Page,
        draw: || Chat01::new().into_any_element(),
    },
    Page {
        name: "chat-02",
        frame: Frame::Page,
        draw: || Chat02::new().into_any_element(),
    },
    Page {
        name: "chat-03",
        frame: Frame::Page,
        draw: || Chat03::new().into_any_element(),
    },
];

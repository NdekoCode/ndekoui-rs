use gpui::IntoElement;

use crate::components::blocks::blog_01::Blog01;
use crate::components::blocks::blog_02::Blog02;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "blog-01",
        frame: Frame::Page,
        draw: || Blog01::new().into_any_element(),
    },
    Page {
        name: "blog-02",
        frame: Frame::Page,
        draw: || Blog02::new().into_any_element(),
    },
];

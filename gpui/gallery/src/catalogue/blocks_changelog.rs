use gpui::IntoElement;

use crate::components::blocks::changelog_01::Changelog01;
use crate::components::blocks::changelog_02::Changelog02;
use crate::components::blocks::changelog_03::Changelog03;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "changelog-01",
        frame: Frame::Page,
        draw: || Changelog01::new().into_any_element(),
    },
    Page {
        name: "changelog-02",
        frame: Frame::Page,
        draw: || Changelog02::new().into_any_element(),
    },
    Page {
        name: "changelog-03",
        frame: Frame::Page,
        draw: || Changelog03::new().into_any_element(),
    },
];

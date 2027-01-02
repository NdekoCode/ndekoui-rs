use gpui::IntoElement;

use crate::components::blocks::team_sections_01::TeamSections01;
use crate::components::blocks::team_sections_02::TeamSections02;
use crate::components::blocks::team_sections_03::TeamSections03;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "team-sections-01",
        frame: Frame::Page,
        draw: || TeamSections01::new().into_any_element(),
    },
    Page {
        name: "team-sections-02",
        frame: Frame::Page,
        draw: || TeamSections02::new().into_any_element(),
    },
    Page {
        name: "team-sections-03",
        frame: Frame::Page,
        draw: || TeamSections03::new().into_any_element(),
    },
];

use gpui::IntoElement;

use crate::components::blocks::team_01::Team01;
use crate::components::blocks::team_02::Team02;
use crate::components::blocks::team_03::Team03;
use crate::components::blocks::team_04::Team04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "team-01",
        frame: Frame::Page,
        draw: || Team01::new().into_any_element(),
    },
    Page {
        name: "team-02",
        frame: Frame::Page,
        draw: || Team02::new().into_any_element(),
    },
    Page {
        name: "team-03",
        frame: Frame::Page,
        draw: || Team03::new().into_any_element(),
    },
    Page {
        name: "team-04",
        frame: Frame::Page,
        draw: || Team04::new().into_any_element(),
    },
];

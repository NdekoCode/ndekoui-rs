use gpui::IntoElement;

use crate::components::teams::teams_01::Teams01;
use crate::components::teams::teams_02::Teams02;
use crate::components::teams::teams_03::Teams03;
use crate::components::teams::teams_04::Teams04;
use crate::components::teams::teams_05::Teams05;
use crate::components::teams::teams_06::Teams06;
use crate::components::teams::teams_07::Teams07;
use crate::components::teams::teams_08::Teams08;
use crate::components::teams::teams_09::Teams09;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "teams-01",
        frame: Frame::Wide,
        draw: || Teams01::new().into_any_element(),
    },
    Page {
        name: "teams-02",
        frame: Frame::Compact,
        draw: || Teams02::new().into_any_element(),
    },
    Page {
        name: "teams-03",
        frame: Frame::Full,
        draw: || Teams03::new().into_any_element(),
    },
    Page {
        name: "teams-04",
        frame: Frame::Wide,
        draw: || Teams04::new().into_any_element(),
    },
    Page {
        name: "teams-05",
        frame: Frame::Wide,
        draw: || Teams05::new().into_any_element(),
    },
    Page {
        name: "teams-06",
        frame: Frame::Full,
        draw: || Teams06::new().into_any_element(),
    },
    Page {
        name: "teams-07",
        frame: Frame::Compact,
        draw: || Teams07::new().into_any_element(),
    },
    Page {
        name: "teams-08",
        frame: Frame::Wide,
        draw: || Teams08::new().into_any_element(),
    },
    Page {
        name: "teams-09",
        frame: Frame::Wide,
        draw: || Teams09::new().into_any_element(),
    },
];

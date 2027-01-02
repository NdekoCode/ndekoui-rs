use gpui::IntoElement;

use crate::components::popover::popover_01::Popover01;
use crate::components::popover::popover_02::Popover02;
use crate::components::popover::popover_03::Popover03;
use crate::components::popover::popover_04::Popover04;
use crate::components::popover::popover_05::Popover05;
use crate::components::popover::popover_06::Popover06;
use crate::components::popover::popover_07::Popover07;
use crate::components::popover::popover_08::Popover08;
use crate::components::popover::popover_09::Popover09;
use crate::components::popover::popover_10::Popover10;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "popover-01",
        frame: Frame::Compact,
        draw: || Popover01::new().into_any_element(),
    },
    Page {
        name: "popover-02",
        frame: Frame::Compact,
        draw: || Popover02::new().into_any_element(),
    },
    Page {
        name: "popover-03",
        frame: Frame::Compact,
        draw: || Popover03::new().into_any_element(),
    },
    Page {
        name: "popover-04",
        frame: Frame::Compact,
        draw: || Popover04::new().into_any_element(),
    },
    Page {
        name: "popover-05",
        frame: Frame::Compact,
        draw: || Popover05::new().into_any_element(),
    },
    Page {
        name: "popover-06",
        frame: Frame::Compact,
        draw: || Popover06::new().into_any_element(),
    },
    Page {
        name: "popover-07",
        frame: Frame::Compact,
        draw: || Popover07::new().into_any_element(),
    },
    Page {
        name: "popover-08",
        frame: Frame::Compact,
        draw: || Popover08::new().into_any_element(),
    },
    Page {
        name: "popover-09",
        frame: Frame::Compact,
        draw: || Popover09::new().into_any_element(),
    },
    Page {
        name: "popover-10",
        frame: Frame::Compact,
        draw: || Popover10::new().into_any_element(),
    },
];

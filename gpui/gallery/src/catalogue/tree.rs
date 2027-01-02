use gpui::IntoElement;

use crate::components::tree::tree_01::Tree01;
use crate::components::tree::tree_02::Tree02;
use crate::components::tree::tree_03::Tree03;
use crate::components::tree::tree_04::Tree04;
use crate::components::tree::tree_05::Tree05;
use crate::components::tree::tree_06::Tree06;
use crate::components::tree::tree_07::Tree07;
use crate::components::tree::tree_08::Tree08;
use crate::components::tree::tree_09::Tree09;
use crate::components::tree::tree_10::Tree10;
use crate::components::tree::tree_11::Tree11;
use crate::components::tree::tree_12::Tree12;
use crate::components::tree::tree_13::Tree13;
use crate::components::tree::tree_14::Tree14;
use crate::components::tree::tree_15::Tree15;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "tree-01",
        frame: Frame::Compact,
        draw: || Tree01::new().into_any_element(),
    },
    Page {
        name: "tree-02",
        frame: Frame::Compact,
        draw: || Tree02::new().into_any_element(),
    },
    Page {
        name: "tree-03",
        frame: Frame::Compact,
        draw: || Tree03::new().into_any_element(),
    },
    Page {
        name: "tree-04",
        frame: Frame::Compact,
        draw: || Tree04::new().into_any_element(),
    },
    Page {
        name: "tree-05",
        frame: Frame::Compact,
        draw: || Tree05::new().into_any_element(),
    },
    Page {
        name: "tree-06",
        frame: Frame::Compact,
        draw: || Tree06::new().into_any_element(),
    },
    Page {
        name: "tree-07",
        frame: Frame::Compact,
        draw: || Tree07::new().into_any_element(),
    },
    Page {
        name: "tree-08",
        frame: Frame::Compact,
        draw: || Tree08::new().into_any_element(),
    },
    Page {
        name: "tree-09",
        frame: Frame::Compact,
        draw: || Tree09::new().into_any_element(),
    },
    Page {
        name: "tree-10",
        frame: Frame::Compact,
        draw: || Tree10::new().into_any_element(),
    },
    Page {
        name: "tree-11",
        frame: Frame::Compact,
        draw: || Tree11::new().into_any_element(),
    },
    Page {
        name: "tree-12",
        frame: Frame::Compact,
        draw: || Tree12::new().into_any_element(),
    },
    Page {
        name: "tree-13",
        frame: Frame::Compact,
        draw: || Tree13::new().into_any_element(),
    },
    Page {
        name: "tree-14",
        frame: Frame::Compact,
        draw: || Tree14::new().into_any_element(),
    },
    Page {
        name: "tree-15",
        frame: Frame::Compact,
        draw: || Tree15::new().into_any_element(),
    },
];

use gpui::IntoElement;

use crate::components::avatar::avatar_01::Avatar01;
use crate::components::avatar::avatar_02::Avatar02;
use crate::components::avatar::avatar_03::Avatar03;
use crate::components::avatar::avatar_04::Avatar04;
use crate::components::avatar::avatar_05::Avatar05;
use crate::components::avatar::avatar_06::Avatar06;
use crate::components::avatar::avatar_07::Avatar07;
use crate::components::avatar::avatar_08::Avatar08;
use crate::components::avatar::avatar_09::Avatar09;
use crate::components::avatar::avatar_10::Avatar10;
use crate::components::avatar::avatar_11::Avatar11;
use crate::components::avatar::avatar_12::Avatar12;
use crate::components::avatar::avatar_13::Avatar13;
use crate::components::avatar::avatar_14::Avatar14;
use crate::components::avatar::avatar_15::Avatar15;
use crate::components::avatar::avatar_16::Avatar16;
use crate::components::avatar::avatar_17::Avatar17;
use crate::components::avatar::avatar_18::Avatar18;
use crate::components::avatar::avatar_19::Avatar19;
use crate::components::avatar::avatar_20::Avatar20;
use crate::components::avatar::avatar_21::Avatar21;
use crate::components::avatar::avatar_22::Avatar22;
use crate::components::avatar::avatar_23::Avatar23;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "avatar-01",
        frame: Frame::Compact,
        draw: || Avatar01::new().into_any_element(),
    },
    Page {
        name: "avatar-02",
        frame: Frame::Compact,
        draw: || Avatar02::new().into_any_element(),
    },
    Page {
        name: "avatar-03",
        frame: Frame::Compact,
        draw: || Avatar03::new().into_any_element(),
    },
    Page {
        name: "avatar-04",
        frame: Frame::Compact,
        draw: || Avatar04::new().into_any_element(),
    },
    Page {
        name: "avatar-05",
        frame: Frame::Compact,
        draw: || Avatar05::new().into_any_element(),
    },
    Page {
        name: "avatar-06",
        frame: Frame::Compact,
        draw: || Avatar06::new().into_any_element(),
    },
    Page {
        name: "avatar-07",
        frame: Frame::Compact,
        draw: || Avatar07::new().into_any_element(),
    },
    Page {
        name: "avatar-08",
        frame: Frame::Compact,
        draw: || Avatar08::new().into_any_element(),
    },
    Page {
        name: "avatar-09",
        frame: Frame::Compact,
        draw: || Avatar09::new().into_any_element(),
    },
    Page {
        name: "avatar-10",
        frame: Frame::Compact,
        draw: || Avatar10::new().into_any_element(),
    },
    Page {
        name: "avatar-11",
        frame: Frame::Compact,
        draw: || Avatar11::new().into_any_element(),
    },
    Page {
        name: "avatar-12",
        frame: Frame::Compact,
        draw: || Avatar12::new().into_any_element(),
    },
    Page {
        name: "avatar-13",
        frame: Frame::Compact,
        draw: || Avatar13::new().into_any_element(),
    },
    Page {
        name: "avatar-14",
        frame: Frame::Compact,
        draw: || Avatar14::new().into_any_element(),
    },
    Page {
        name: "avatar-15",
        frame: Frame::Compact,
        draw: || Avatar15::new().into_any_element(),
    },
    Page {
        name: "avatar-16",
        frame: Frame::Compact,
        draw: || Avatar16::new().into_any_element(),
    },
    Page {
        name: "avatar-17",
        frame: Frame::Compact,
        draw: || Avatar17::new().into_any_element(),
    },
    Page {
        name: "avatar-18",
        frame: Frame::Compact,
        draw: || Avatar18::new().into_any_element(),
    },
    Page {
        name: "avatar-19",
        frame: Frame::Compact,
        draw: || Avatar19::new().into_any_element(),
    },
    Page {
        name: "avatar-20",
        frame: Frame::Compact,
        draw: || Avatar20::new().into_any_element(),
    },
    Page {
        name: "avatar-21",
        frame: Frame::Compact,
        draw: || Avatar21::new().into_any_element(),
    },
    Page {
        name: "avatar-22",
        frame: Frame::Compact,
        draw: || Avatar22::new().into_any_element(),
    },
    Page {
        name: "avatar-23",
        frame: Frame::Compact,
        draw: || Avatar23::new().into_any_element(),
    },
];

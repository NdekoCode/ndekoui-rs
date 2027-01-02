use gpui::IntoElement;

use crate::components::tooltip::tooltip_01::Tooltip01;
use crate::components::tooltip::tooltip_02::Tooltip02;
use crate::components::tooltip::tooltip_03::Tooltip03;
use crate::components::tooltip::tooltip_04::Tooltip04;
use crate::components::tooltip::tooltip_05::Tooltip05;
use crate::components::tooltip::tooltip_06::Tooltip06;
use crate::components::tooltip::tooltip_07::Tooltip07;
use crate::components::tooltip::tooltip_08::Tooltip08;
use crate::components::tooltip::tooltip_09::Tooltip09;
use crate::components::tooltip::tooltip_10::Tooltip10;
use crate::components::tooltip::tooltip_11::Tooltip11;
use crate::components::tooltip::tooltip_12::Tooltip12;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "tooltip-01",
        frame: Frame::Compact,
        draw: || Tooltip01::new().into_any_element(),
    },
    Page {
        name: "tooltip-02",
        frame: Frame::Compact,
        draw: || Tooltip02::new().into_any_element(),
    },
    Page {
        name: "tooltip-03",
        frame: Frame::Compact,
        draw: || Tooltip03::new().into_any_element(),
    },
    Page {
        name: "tooltip-04",
        frame: Frame::Compact,
        draw: || Tooltip04::new().into_any_element(),
    },
    Page {
        name: "tooltip-05",
        frame: Frame::Compact,
        draw: || Tooltip05::new().into_any_element(),
    },
    Page {
        name: "tooltip-06",
        frame: Frame::Compact,
        draw: || Tooltip06::new().into_any_element(),
    },
    Page {
        name: "tooltip-07",
        frame: Frame::Compact,
        draw: || Tooltip07::new().into_any_element(),
    },
    Page {
        name: "tooltip-08",
        frame: Frame::Compact,
        draw: || Tooltip08::new().into_any_element(),
    },
    Page {
        name: "tooltip-09",
        frame: Frame::Wide,
        draw: || Tooltip09::new().into_any_element(),
    },
    Page {
        name: "tooltip-10",
        frame: Frame::Compact,
        draw: || Tooltip10::new().into_any_element(),
    },
    Page {
        name: "tooltip-11",
        frame: Frame::Compact,
        draw: || Tooltip11::new().into_any_element(),
    },
    Page {
        name: "tooltip-12",
        frame: Frame::Compact,
        draw: || Tooltip12::new().into_any_element(),
    },
];

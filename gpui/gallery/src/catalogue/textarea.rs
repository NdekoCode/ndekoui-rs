use gpui::IntoElement;

use crate::components::textarea::textarea_01::Textarea01;
use crate::components::textarea::textarea_02::Textarea02;
use crate::components::textarea::textarea_03::Textarea03;
use crate::components::textarea::textarea_04::Textarea04;
use crate::components::textarea::textarea_05::Textarea05;
use crate::components::textarea::textarea_06::Textarea06;
use crate::components::textarea::textarea_07::Textarea07;
use crate::components::textarea::textarea_08::Textarea08;
use crate::components::textarea::textarea_09::Textarea09;
use crate::components::textarea::textarea_10::Textarea10;
use crate::components::textarea::textarea_11::Textarea11;
use crate::components::textarea::textarea_12::Textarea12;
use crate::components::textarea::textarea_13::Textarea13;
use crate::components::textarea::textarea_14::Textarea14;
use crate::components::textarea::textarea_15::Textarea15;
use crate::components::textarea::textarea_16::Textarea16;
use crate::components::textarea::textarea_17::Textarea17;
use crate::components::textarea::textarea_18::Textarea18;
use crate::components::textarea::textarea_19::Textarea19;
use crate::components::textarea::textarea_20::Textarea20;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "textarea-01",
        frame: Frame::Compact,
        draw: || Textarea01::new().into_any_element(),
    },
    Page {
        name: "textarea-02",
        frame: Frame::Compact,
        draw: || Textarea02::new().into_any_element(),
    },
    Page {
        name: "textarea-03",
        frame: Frame::Compact,
        draw: || Textarea03::new().into_any_element(),
    },
    Page {
        name: "textarea-04",
        frame: Frame::Compact,
        draw: || Textarea04::new().into_any_element(),
    },
    Page {
        name: "textarea-05",
        frame: Frame::Compact,
        draw: || Textarea05::new().into_any_element(),
    },
    Page {
        name: "textarea-06",
        frame: Frame::Compact,
        draw: || Textarea06::new().into_any_element(),
    },
    Page {
        name: "textarea-07",
        frame: Frame::Compact,
        draw: || Textarea07::new().into_any_element(),
    },
    Page {
        name: "textarea-08",
        frame: Frame::Compact,
        draw: || Textarea08::new().into_any_element(),
    },
    Page {
        name: "textarea-09",
        frame: Frame::Compact,
        draw: || Textarea09::new().into_any_element(),
    },
    Page {
        name: "textarea-10",
        frame: Frame::Compact,
        draw: || Textarea10::new().into_any_element(),
    },
    Page {
        name: "textarea-11",
        frame: Frame::Compact,
        draw: || Textarea11::new().into_any_element(),
    },
    Page {
        name: "textarea-12",
        frame: Frame::Compact,
        draw: || Textarea12::new().into_any_element(),
    },
    Page {
        name: "textarea-13",
        frame: Frame::Compact,
        draw: || Textarea13::new().into_any_element(),
    },
    Page {
        name: "textarea-14",
        frame: Frame::Compact,
        draw: || Textarea14::new().into_any_element(),
    },
    Page {
        name: "textarea-15",
        frame: Frame::Compact,
        draw: || Textarea15::new().into_any_element(),
    },
    Page {
        name: "textarea-16",
        frame: Frame::Compact,
        draw: || Textarea16::new().into_any_element(),
    },
    Page {
        name: "textarea-17",
        frame: Frame::Compact,
        draw: || Textarea17::new().into_any_element(),
    },
    Page {
        name: "textarea-18",
        frame: Frame::Compact,
        draw: || Textarea18::new().into_any_element(),
    },
    Page {
        name: "textarea-19",
        frame: Frame::Compact,
        draw: || Textarea19::new().into_any_element(),
    },
    Page {
        name: "textarea-20",
        frame: Frame::Compact,
        draw: || Textarea20::new().into_any_element(),
    },
];

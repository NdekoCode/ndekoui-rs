use gpui::IntoElement;

use crate::components::slider::slider_01::Slider01;
use crate::components::slider::slider_02::Slider02;
use crate::components::slider::slider_03::Slider03;
use crate::components::slider::slider_04::Slider04;
use crate::components::slider::slider_05::Slider05;
use crate::components::slider::slider_06::Slider06;
use crate::components::slider::slider_07::Slider07;
use crate::components::slider::slider_08::Slider08;
use crate::components::slider::slider_09::Slider09;
use crate::components::slider::slider_10::Slider10;
use crate::components::slider::slider_11::Slider11;
use crate::components::slider::slider_12::Slider12;
use crate::components::slider::slider_13::Slider13;
use crate::components::slider::slider_14::Slider14;
use crate::components::slider::slider_15::Slider15;
use crate::components::slider::slider_16::Slider16;
use crate::components::slider::slider_17::Slider17;
use crate::components::slider::slider_18::Slider18;
use crate::components::slider::slider_19::Slider19;
use crate::components::slider::slider_20::Slider20;
use crate::components::slider::slider_21::Slider21;
use crate::components::slider::slider_22::Slider22;
use crate::components::slider::slider_23::Slider23;
use crate::components::slider::slider_24::Slider24;
use crate::components::slider::slider_25::Slider25;
use crate::components::slider::slider_26::Slider26;
use crate::components::slider::slider_27::Slider27;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "slider-01",
        frame: Frame::Compact,
        draw: || Slider01::new().into_any_element(),
    },
    Page {
        name: "slider-02",
        frame: Frame::Compact,
        draw: || Slider02::new().into_any_element(),
    },
    Page {
        name: "slider-03",
        frame: Frame::Compact,
        draw: || Slider03::new().into_any_element(),
    },
    Page {
        name: "slider-04",
        frame: Frame::Compact,
        draw: || Slider04::new().into_any_element(),
    },
    Page {
        name: "slider-05",
        frame: Frame::Compact,
        draw: || Slider05::new().into_any_element(),
    },
    Page {
        name: "slider-06",
        frame: Frame::Compact,
        draw: || Slider06::new().into_any_element(),
    },
    Page {
        name: "slider-07",
        frame: Frame::Compact,
        draw: || Slider07::new().into_any_element(),
    },
    Page {
        name: "slider-08",
        frame: Frame::Compact,
        draw: || Slider08::new().into_any_element(),
    },
    Page {
        name: "slider-09",
        frame: Frame::Compact,
        draw: || Slider09::new().into_any_element(),
    },
    Page {
        name: "slider-10",
        frame: Frame::Compact,
        draw: || Slider10::new().into_any_element(),
    },
    Page {
        name: "slider-11",
        frame: Frame::Compact,
        draw: || Slider11::new().into_any_element(),
    },
    Page {
        name: "slider-12",
        frame: Frame::Compact,
        draw: || Slider12::new().into_any_element(),
    },
    Page {
        name: "slider-13",
        frame: Frame::Compact,
        draw: || Slider13::new().into_any_element(),
    },
    Page {
        name: "slider-14",
        frame: Frame::Wide,
        draw: || Slider14::new().into_any_element(),
    },
    Page {
        name: "slider-15",
        frame: Frame::Compact,
        draw: || Slider15::new().into_any_element(),
    },
    Page {
        name: "slider-16",
        frame: Frame::Compact,
        draw: || Slider16::new().into_any_element(),
    },
    Page {
        name: "slider-17",
        frame: Frame::Compact,
        draw: || Slider17::new().into_any_element(),
    },
    Page {
        name: "slider-18",
        frame: Frame::Compact,
        draw: || Slider18::new().into_any_element(),
    },
    Page {
        name: "slider-19",
        frame: Frame::Compact,
        draw: || Slider19::new().into_any_element(),
    },
    Page {
        name: "slider-20",
        frame: Frame::Compact,
        draw: || Slider20::new().into_any_element(),
    },
    Page {
        name: "slider-21",
        frame: Frame::Compact,
        draw: || Slider21::new().into_any_element(),
    },
    Page {
        name: "slider-22",
        frame: Frame::Compact,
        draw: || Slider22::new().into_any_element(),
    },
    Page {
        name: "slider-23",
        frame: Frame::Compact,
        draw: || Slider23::new().into_any_element(),
    },
    Page {
        name: "slider-24",
        frame: Frame::Compact,
        draw: || Slider24::new().into_any_element(),
    },
    Page {
        name: "slider-25",
        frame: Frame::Compact,
        draw: || Slider25::new().into_any_element(),
    },
    Page {
        name: "slider-26",
        frame: Frame::Compact,
        draw: || Slider26::new().into_any_element(),
    },
    Page {
        name: "slider-27",
        frame: Frame::Wide,
        draw: || Slider27::new().into_any_element(),
    },
];

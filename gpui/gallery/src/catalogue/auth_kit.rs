use gpui::IntoElement;

use crate::components::auth_kit::auth_kit_01::AuthKit01;
use crate::components::auth_kit::auth_kit_02::AuthKit02;
use crate::components::auth_kit::auth_kit_03::AuthKit03;
use crate::components::auth_kit::auth_kit_04::AuthKit04;
use crate::components::auth_kit::auth_kit_05::AuthKit05;
use crate::components::auth_kit::auth_kit_06::AuthKit06;
use crate::components::auth_kit::auth_kit_07::AuthKit07;
use crate::components::auth_kit::auth_kit_08::AuthKit08;
use crate::components::auth_kit::auth_kit_09::AuthKit09;
use crate::components::auth_kit::auth_kit_10::AuthKit10;
use crate::components::auth_kit::auth_kit_11::AuthKit11;
use crate::components::auth_kit::auth_kit_12::AuthKit12;
use crate::components::auth_kit::auth_kit_13::AuthKit13;
use crate::components::auth_kit::auth_kit_14::AuthKit14;
use crate::components::auth_kit::auth_kit_15::AuthKit15;
use crate::components::auth_kit::auth_kit_16::AuthKit16;
use crate::components::auth_kit::auth_kit_17::AuthKit17;
use crate::components::auth_kit::auth_kit_18::AuthKit18;
use crate::components::auth_kit::auth_kit_19::AuthKit19;
use crate::components::auth_kit::auth_kit_20::AuthKit20;
use crate::components::auth_kit::auth_kit_21::AuthKit21;
use crate::components::auth_kit::auth_kit_22::AuthKit22;
use crate::components::auth_kit::auth_kit_23::AuthKit23;
use crate::components::auth_kit::auth_kit_24::AuthKit24;
use crate::components::auth_kit::auth_kit_25::AuthKit25;
use crate::components::auth_kit::auth_kit_26::AuthKit26;
use crate::components::auth_kit::auth_kit_27::AuthKit27;
use crate::components::auth_kit::auth_kit_28::AuthKit28;
use crate::components::auth_kit::auth_kit_29::AuthKit29;
use crate::components::auth_kit::auth_kit_30::AuthKit30;
use crate::components::auth_kit::auth_kit_31::AuthKit31;
use crate::components::auth_kit::auth_kit_32::AuthKit32;
use crate::components::auth_kit::auth_kit_33::AuthKit33;
use crate::components::auth_kit::auth_kit_34::AuthKit34;
use crate::components::auth_kit::auth_kit_35::AuthKit35;
use crate::components::auth_kit::auth_kit_36::AuthKit36;
use crate::components::auth_kit::auth_kit_37::AuthKit37;
use crate::components::auth_kit::auth_kit_38::AuthKit38;
use crate::components::auth_kit::auth_kit_39::AuthKit39;
use crate::components::auth_kit::auth_kit_40::AuthKit40;
use crate::components::auth_kit::auth_kit_41::AuthKit41;
use crate::components::auth_kit::auth_kit_42::AuthKit42;
use crate::components::auth_kit::auth_kit_43::AuthKit43;
use crate::components::auth_kit::auth_kit_44::AuthKit44;
use crate::components::auth_kit::auth_kit_45::AuthKit45;
use crate::components::auth_kit::auth_kit_46::AuthKit46;
use crate::components::auth_kit::auth_kit_47::AuthKit47;
use crate::components::auth_kit::auth_kit_48::AuthKit48;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "auth-kit-01",
        frame: Frame::Compact,
        draw: || AuthKit01::new().into_any_element(),
    },
    Page {
        name: "auth-kit-02",
        frame: Frame::Compact,
        draw: || AuthKit02::new().into_any_element(),
    },
    Page {
        name: "auth-kit-03",
        frame: Frame::Compact,
        draw: || AuthKit03::new().into_any_element(),
    },
    Page {
        name: "auth-kit-04",
        frame: Frame::Compact,
        draw: || AuthKit04::new().into_any_element(),
    },
    Page {
        name: "auth-kit-05",
        frame: Frame::Compact,
        draw: || AuthKit05::new().into_any_element(),
    },
    Page {
        name: "auth-kit-06",
        frame: Frame::Compact,
        draw: || AuthKit06::new().into_any_element(),
    },
    Page {
        name: "auth-kit-07",
        frame: Frame::Wide,
        draw: || AuthKit07::new().into_any_element(),
    },
    Page {
        name: "auth-kit-08",
        frame: Frame::Compact,
        draw: || AuthKit08::new().into_any_element(),
    },
    Page {
        name: "auth-kit-09",
        frame: Frame::Compact,
        draw: || AuthKit09::new().into_any_element(),
    },
    Page {
        name: "auth-kit-10",
        frame: Frame::Compact,
        draw: || AuthKit10::new().into_any_element(),
    },
    Page {
        name: "auth-kit-11",
        frame: Frame::Compact,
        draw: || AuthKit11::new().into_any_element(),
    },
    Page {
        name: "auth-kit-12",
        frame: Frame::Compact,
        draw: || AuthKit12::new().into_any_element(),
    },
    Page {
        name: "auth-kit-13",
        frame: Frame::Wide,
        draw: || AuthKit13::new().into_any_element(),
    },
    Page {
        name: "auth-kit-14",
        frame: Frame::Compact,
        draw: || AuthKit14::new().into_any_element(),
    },
    Page {
        name: "auth-kit-15",
        frame: Frame::Compact,
        draw: || AuthKit15::new().into_any_element(),
    },
    Page {
        name: "auth-kit-16",
        frame: Frame::Compact,
        draw: || AuthKit16::new().into_any_element(),
    },
    Page {
        name: "auth-kit-17",
        frame: Frame::Compact,
        draw: || AuthKit17::new().into_any_element(),
    },
    Page {
        name: "auth-kit-18",
        frame: Frame::Compact,
        draw: || AuthKit18::new().into_any_element(),
    },
    Page {
        name: "auth-kit-19",
        frame: Frame::Compact,
        draw: || AuthKit19::new().into_any_element(),
    },
    Page {
        name: "auth-kit-20",
        frame: Frame::Wide,
        draw: || AuthKit20::new().into_any_element(),
    },
    Page {
        name: "auth-kit-21",
        frame: Frame::Compact,
        draw: || AuthKit21::new().into_any_element(),
    },
    Page {
        name: "auth-kit-22",
        frame: Frame::Wide,
        draw: || AuthKit22::new().into_any_element(),
    },
    Page {
        name: "auth-kit-23",
        frame: Frame::Compact,
        draw: || AuthKit23::new().into_any_element(),
    },
    Page {
        name: "auth-kit-24",
        frame: Frame::Compact,
        draw: || AuthKit24::new().into_any_element(),
    },
    Page {
        name: "auth-kit-25",
        frame: Frame::Wide,
        draw: || AuthKit25::new().into_any_element(),
    },
    Page {
        name: "auth-kit-26",
        frame: Frame::Compact,
        draw: || AuthKit26::new().into_any_element(),
    },
    Page {
        name: "auth-kit-27",
        frame: Frame::Compact,
        draw: || AuthKit27::new().into_any_element(),
    },
    Page {
        name: "auth-kit-28",
        frame: Frame::Wide,
        draw: || AuthKit28::new().into_any_element(),
    },
    Page {
        name: "auth-kit-29",
        frame: Frame::Full,
        draw: || AuthKit29::new().into_any_element(),
    },
    Page {
        name: "auth-kit-30",
        frame: Frame::Full,
        draw: || AuthKit30::new().into_any_element(),
    },
    Page {
        name: "auth-kit-31",
        frame: Frame::Wide,
        draw: || AuthKit31::new().into_any_element(),
    },
    Page {
        name: "auth-kit-32",
        frame: Frame::Wide,
        draw: || AuthKit32::new().into_any_element(),
    },
    Page {
        name: "auth-kit-33",
        frame: Frame::Wide,
        draw: || AuthKit33::new().into_any_element(),
    },
    Page {
        name: "auth-kit-34",
        frame: Frame::Compact,
        draw: || AuthKit34::new().into_any_element(),
    },
    Page {
        name: "auth-kit-35",
        frame: Frame::Wide,
        draw: || AuthKit35::new().into_any_element(),
    },
    Page {
        name: "auth-kit-36",
        frame: Frame::Wide,
        draw: || AuthKit36::new().into_any_element(),
    },
    Page {
        name: "auth-kit-37",
        frame: Frame::Wide,
        draw: || AuthKit37::new().into_any_element(),
    },
    Page {
        name: "auth-kit-38",
        frame: Frame::Wide,
        draw: || AuthKit38::new().into_any_element(),
    },
    Page {
        name: "auth-kit-39",
        frame: Frame::Wide,
        draw: || AuthKit39::new().into_any_element(),
    },
    Page {
        name: "auth-kit-40",
        frame: Frame::Wide,
        draw: || AuthKit40::new().into_any_element(),
    },
    Page {
        name: "auth-kit-41",
        frame: Frame::Wide,
        draw: || AuthKit41::new().into_any_element(),
    },
    Page {
        name: "auth-kit-42",
        frame: Frame::Wide,
        draw: || AuthKit42::new().into_any_element(),
    },
    Page {
        name: "auth-kit-43",
        frame: Frame::Wide,
        draw: || AuthKit43::new().into_any_element(),
    },
    Page {
        name: "auth-kit-44",
        frame: Frame::Wide,
        draw: || AuthKit44::new().into_any_element(),
    },
    Page {
        name: "auth-kit-45",
        frame: Frame::Compact,
        draw: || AuthKit45::new().into_any_element(),
    },
    Page {
        name: "auth-kit-46",
        frame: Frame::Compact,
        draw: || AuthKit46::new().into_any_element(),
    },
    Page {
        name: "auth-kit-47",
        frame: Frame::Wide,
        draw: || AuthKit47::new().into_any_element(),
    },
    Page {
        name: "auth-kit-48",
        frame: Frame::Compact,
        draw: || AuthKit48::new().into_any_element(),
    },
];

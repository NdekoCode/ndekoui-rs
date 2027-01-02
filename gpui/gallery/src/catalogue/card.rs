use gpui::IntoElement;

use crate::components::card::card_01::Card01;
use crate::components::card::card_02::Card02;
use crate::components::card::card_03::Card03;
use crate::components::card::card_04::Card04;
use crate::components::card::card_05::Card05;
use crate::components::card::card_06::Card06;
use crate::components::card::card_07::Card07;
use crate::components::card::card_08::Card08;
use crate::components::card::card_09::Card09;
use crate::components::card::card_10::Card10;
use crate::components::card::card_11::Card11;
use crate::components::card::card_12::Card12;
use crate::components::card::card_13::Card13;
use crate::components::card::card_14::Card14;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "card-01",
        frame: Frame::Compact,
        draw: || Card01::new().into_any_element(),
    },
    Page {
        name: "card-02",
        frame: Frame::Compact,
        draw: || Card02::new().into_any_element(),
    },
    Page {
        name: "card-03",
        frame: Frame::Compact,
        draw: || Card03::new().into_any_element(),
    },
    Page {
        name: "card-04",
        frame: Frame::Compact,
        draw: || Card04::new().into_any_element(),
    },
    Page {
        name: "card-05",
        frame: Frame::Compact,
        draw: || Card05::new().into_any_element(),
    },
    Page {
        name: "card-06",
        frame: Frame::Compact,
        draw: || Card06::new().into_any_element(),
    },
    Page {
        name: "card-07",
        frame: Frame::Compact,
        draw: || Card07::new().into_any_element(),
    },
    Page {
        name: "card-08",
        frame: Frame::Compact,
        draw: || Card08::new().into_any_element(),
    },
    Page {
        name: "card-09",
        frame: Frame::Compact,
        draw: || Card09::new().into_any_element(),
    },
    Page {
        name: "card-10",
        frame: Frame::Compact,
        draw: || Card10::new().into_any_element(),
    },
    Page {
        name: "card-11",
        frame: Frame::Wide,
        draw: || Card11::new().into_any_element(),
    },
    Page {
        name: "card-12",
        frame: Frame::Wide,
        draw: || Card12::new().into_any_element(),
    },
    Page {
        name: "card-13",
        frame: Frame::Compact,
        draw: || Card13::new().into_any_element(),
    },
    Page {
        name: "card-14",
        frame: Frame::Compact,
        draw: || Card14::new().into_any_element(),
    },
];

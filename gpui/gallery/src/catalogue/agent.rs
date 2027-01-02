use gpui::IntoElement;

use crate::components::agent::agent_01::Agent01;
use crate::components::agent::agent_02::Agent02;
use crate::components::agent::agent_03::Agent03;
use crate::components::agent::agent_04::Agent04;
use crate::components::agent::agent_05::Agent05;
use crate::components::agent::agent_06::Agent06;
use crate::components::agent::agent_07::Agent07;
use crate::components::agent::agent_08::Agent08;
use crate::components::agent::agent_09::Agent09;
use crate::components::agent::agent_10::Agent10;
use crate::components::agent::agent_11::Agent11;
use crate::components::agent::agent_12::Agent12;
use crate::components::agent::agent_13::Agent13;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "agent-01",
        frame: Frame::Wide,
        draw: || Agent01::new().into_any_element(),
    },
    Page {
        name: "agent-02",
        frame: Frame::Full,
        draw: || Agent02::new().into_any_element(),
    },
    Page {
        name: "agent-03",
        frame: Frame::Full,
        draw: || Agent03::new().into_any_element(),
    },
    Page {
        name: "agent-04",
        frame: Frame::Wide,
        draw: || Agent04::new().into_any_element(),
    },
    Page {
        name: "agent-05",
        frame: Frame::Wide,
        draw: || Agent05::new().into_any_element(),
    },
    Page {
        name: "agent-06",
        frame: Frame::Full,
        draw: || Agent06::new().into_any_element(),
    },
    Page {
        name: "agent-07",
        frame: Frame::Wide,
        draw: || Agent07::new().into_any_element(),
    },
    Page {
        name: "agent-08",
        frame: Frame::Wide,
        draw: || Agent08::new().into_any_element(),
    },
    Page {
        name: "agent-09",
        frame: Frame::Wide,
        draw: || Agent09::new().into_any_element(),
    },
    Page {
        name: "agent-10",
        frame: Frame::Wide,
        draw: || Agent10::new().into_any_element(),
    },
    Page {
        name: "agent-11",
        frame: Frame::Wide,
        draw: || Agent11::new().into_any_element(),
    },
    Page {
        name: "agent-12",
        frame: Frame::Wide,
        draw: || Agent12::new().into_any_element(),
    },
    Page {
        name: "agent-13",
        frame: Frame::Wide,
        draw: || Agent13::new().into_any_element(),
    },
];

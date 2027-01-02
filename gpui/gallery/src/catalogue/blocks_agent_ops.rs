use gpui::IntoElement;

use crate::components::blocks::agent_ops_01::AgentOps01;
use crate::components::blocks::agent_ops_02::AgentOps02;
use crate::components::blocks::agent_ops_03::AgentOps03;
use crate::components::blocks::agent_ops_04::AgentOps04;
use crate::components::blocks::agent_ops_05::AgentOps05;
use crate::components::blocks::agent_ops_06::AgentOps06;
use crate::components::blocks::agent_ops_07::AgentOps07;
use crate::components::blocks::agent_ops_08::AgentOps08;
use crate::components::blocks::agent_ops_09::AgentOps09;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "agent-ops-01",
        frame: Frame::Page,
        draw: || AgentOps01::new().into_any_element(),
    },
    Page {
        name: "agent-ops-02",
        frame: Frame::Page,
        draw: || AgentOps02::new().into_any_element(),
    },
    Page {
        name: "agent-ops-03",
        frame: Frame::Page,
        draw: || AgentOps03::new().into_any_element(),
    },
    Page {
        name: "agent-ops-04",
        frame: Frame::Page,
        draw: || AgentOps04::new().into_any_element(),
    },
    Page {
        name: "agent-ops-05",
        frame: Frame::Page,
        draw: || AgentOps05::new().into_any_element(),
    },
    Page {
        name: "agent-ops-06",
        frame: Frame::Page,
        draw: || AgentOps06::new().into_any_element(),
    },
    Page {
        name: "agent-ops-07",
        frame: Frame::Page,
        draw: || AgentOps07::new().into_any_element(),
    },
    Page {
        name: "agent-ops-08",
        frame: Frame::Page,
        draw: || AgentOps08::new().into_any_element(),
    },
    Page {
        name: "agent-ops-09",
        frame: Frame::Page,
        draw: || AgentOps09::new().into_any_element(),
    },
];

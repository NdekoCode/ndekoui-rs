use gpui::IntoElement;

use crate::components::blocks::agent_chat_01::AgentChat01;
use crate::components::blocks::agent_chat_02::AgentChat02;
use crate::components::blocks::agent_chat_03::AgentChat03;
use crate::components::blocks::agent_chat_04::AgentChat04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "agent-chat-01",
        frame: Frame::Page,
        draw: || AgentChat01::new().into_any_element(),
    },
    Page {
        name: "agent-chat-02",
        frame: Frame::Page,
        draw: || AgentChat02::new().into_any_element(),
    },
    Page {
        name: "agent-chat-03",
        frame: Frame::Page,
        draw: || AgentChat03::new().into_any_element(),
    },
    Page {
        name: "agent-chat-04",
        frame: Frame::Page,
        draw: || AgentChat04::new().into_any_element(),
    },
];

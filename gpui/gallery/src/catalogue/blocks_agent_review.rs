use gpui::IntoElement;

use crate::components::blocks::agent_review_01::AgentReview01;
use crate::components::blocks::agent_review_02::AgentReview02;
use crate::components::blocks::agent_review_03::AgentReview03;
use crate::components::blocks::agent_review_04::AgentReview04;
use crate::components::blocks::agent_review_05::AgentReview05;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "agent-review-01",
        frame: Frame::Page,
        draw: || AgentReview01::new().into_any_element(),
    },
    Page {
        name: "agent-review-02",
        frame: Frame::Page,
        draw: || AgentReview02::new().into_any_element(),
    },
    Page {
        name: "agent-review-03",
        frame: Frame::Page,
        draw: || AgentReview03::new().into_any_element(),
    },
    Page {
        name: "agent-review-04",
        frame: Frame::Page,
        draw: || AgentReview04::new().into_any_element(),
    },
    Page {
        name: "agent-review-05",
        frame: Frame::Page,
        draw: || AgentReview05::new().into_any_element(),
    },
];

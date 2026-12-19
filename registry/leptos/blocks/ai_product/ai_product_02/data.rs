use crate::components::lib::agent_run::SeriesSlot;

use super::session::AnswerId;

pub struct Workspace {
    pub name: &'static str,
}

pub const WORKSPACE: Workspace = Workspace {
    name: "Nyota Studio",
};

pub struct Person {
    pub name: &'static str,
}

pub const PERSON: Person = Person {
    name: "Grace Mbuyi",
};

pub struct Today {
    pub runs: f64,
    pub finished: f64,
    pub spent_usd: f64,
}

pub const TODAY: Today = Today {
    runs: 38.0,
    finished: 27.0,
    spent_usd: 14.2,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WaitingId {
    Writer,
    Researcher,
    Coder,
    Planner,
}

impl WaitingId {
    /// The row's key in the list.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Writer => "writer",
            Self::Researcher => "researcher",
            Self::Coder => "coder",
            Self::Planner => "planner",
        }
    }

    /// The name a demonstration presses the row's action by.
    pub const fn press(self) -> &'static str {
        match self {
            Self::Writer => "act-writer",
            Self::Researcher => "act-researcher",
            Self::Coder => "act-coder",
            Self::Planner => "act-planner",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Waiting {
    pub id: WaitingId,
    pub agent: &'static str,
    pub series: SeriesSlot,
    pub ask: &'static str,
    pub waited: &'static str,
    pub action: &'static str,
    pub done: &'static str,
}

pub const WAITING: &[Waiting] = &[
    Waiting {
        id: WaitingId::Writer,
        agent: "Writer",
        series: SeriesSlot::Two,
        ask: "Wants to send the Lubumbashi price update to 14 customers",
        waited: "6 min",
        action: "Review draft",
        done: "Draft approved",
    },
    Waiting {
        id: WaitingId::Researcher,
        agent: "Researcher",
        series: SeriesSlot::Three,
        ask: "Two sources disagree on the Goma freight rate",
        waited: "12 min",
        action: "Choose a source",
        done: "Source chosen",
    },
    Waiting {
        id: WaitingId::Coder,
        agent: "Coder",
        series: SeriesSlot::One,
        ask: "Asks to merge the invoice export fix",
        waited: "21 min",
        action: "Approve merge",
        done: "Merge approved",
    },
    Waiting {
        id: WaitingId::Planner,
        agent: "Planner",
        series: SeriesSlot::Four,
        ask: "Needs a start date for the Kinshasa launch plan",
        waited: "34 min",
        action: "Pick a date",
        done: "Date picked",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SuggestionId {
    Finished,
    Waiting,
    Spend,
}

pub struct Suggestion {
    pub id: SuggestionId,
    pub label: &'static str,
    pub question: &'static str,
    pub answer: &'static str,
}

pub const SUGGESTIONS: &[Suggestion] = &[
    Suggestion {
        id: SuggestionId::Finished,
        label: "Finished yesterday",
        question: "What did the agents finish yesterday?",
        answer: "31 tasks finished yesterday: 12 customer updates drafted, 9 invoices matched, 7 fixes merged and 3 reports filed. Nothing failed.",
    },
    Suggestion {
        id: SuggestionId::Waiting,
        label: "Customers waiting",
        question: "Which customers are waiting for a reply?",
        answer: "Four customers wrote in the last hour: two in Kinshasa, one in Goma and one in Lubumbashi. The Writer has a draft ready for each.",
    },
    Suggestion {
        id: SuggestionId::Spend,
        label: "Research spend",
        question: "How much did research cost this week?",
        answer: "Research runs cost $64 this week, which is 30% of the $212 spent this month.",
    },
];

pub const NO_ANSWER: &str =
    "This sample answers the three suggested questions. Pick one to see how an answer lands.";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ActionId {
    Task,
    Agent,
    App,
    Invite,
}

pub struct QuickAction {
    pub id: ActionId,
    pub label: &'static str,
    pub hint: &'static str,
}

pub const ACTIONS: &[QuickAction] = &[
    QuickAction {
        id: ActionId::Task,
        label: "New task",
        hint: "Give an agent a job",
    },
    QuickAction {
        id: ActionId::Agent,
        label: "Create an agent",
        hint: "Name it, set its job",
    },
    QuickAction {
        id: ActionId::App,
        label: "Connect an app",
        hint: "Notion, Linear, Gmail",
    },
    QuickAction {
        id: ActionId::Invite,
        label: "Invite a teammate",
        hint: "Share the reviews",
    },
];

pub const WEEK_DAYS: &[&str] = &["Mon", "Tue", "Wed", "Thu", "Fri"];

pub struct Spend {
    pub used_usd: f64,
    pub budget_usd: f64,
    pub by_day: &'static [f64],
}

pub const SPEND: Spend = Spend {
    used_usd: 212.0,
    budget_usd: 400.0,
    by_day: &[28.0, 36.0, 31.0, 40.0, 14.2],
};

pub struct TasksDone {
    pub total: f64,
    pub by_day: &'static [f64],
}

pub const TASKS_DONE: TasksDone = TasksDone {
    total: 124.0,
    by_day: &[22.0, 29.0, 26.0, 20.0, 27.0],
};

/// The suggestion a question asks, whatever its case and outer spaces.
pub fn suggestion_of(question: &str) -> Option<&'static Suggestion> {
    let wanted = question.trim().to_lowercase();
    SUGGESTIONS
        .iter()
        .find(|suggestion| suggestion.question.to_lowercase() == wanted)
}

fn suggestion_answer_of(id: SuggestionId) -> &'static str {
    let found = SUGGESTIONS.iter().find(|candidate| candidate.id == id);
    let Some(suggestion) = found else {
        return NO_ANSWER;
    };
    suggestion.answer
}

/// The text of an answer: a suggestion's, or the note for a question the
/// sample does not know.
pub fn answer_text_of(id: AnswerId) -> &'static str {
    match id {
        AnswerId::Suggested(suggestion) => suggestion_answer_of(suggestion),
        AnswerId::Unknown => NO_ANSWER,
    }
}

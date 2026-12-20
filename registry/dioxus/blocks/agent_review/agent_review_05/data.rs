use crate::components::lib::agent_run::SeriesSlot;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentId {
    Writer,
    Reviewer,
}

impl AgentId {
    pub fn key(self) -> &'static str {
        match self {
            Self::Writer => "writer",
            Self::Reviewer => "reviewer",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DocAgent {
    pub id: AgentId,
    pub name: &'static str,
    pub series: SeriesSlot,
}

pub static WRITER: DocAgent = DocAgent {
    id: AgentId::Writer,
    name: "Writer",
    series: SeriesSlot::Three,
};

pub static REVIEWER: DocAgent = DocAgent {
    id: AgentId::Reviewer,
    name: "Reviewer",
    series: SeriesSlot::Four,
};

pub fn agent_of(id: AgentId) -> &'static DocAgent {
    match id {
        AgentId::Writer => &WRITER,
        AgentId::Reviewer => &REVIEWER,
    }
}

pub const AGENT_ORDER: [AgentId; 2] = [AgentId::Writer, AgentId::Reviewer];

pub const DOC_TITLE: &str = "Invoice export: product brief";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeId {
    C1,
    C2,
}

impl ChangeId {
    pub fn key(self) -> &'static str {
        match self {
            Self::C1 => "c1",
            Self::C2 => "c2",
        }
    }
}

pub struct TrackedChange {
    pub author: AgentId,
    /// What the suggestion strikes out; empty for a pure insertion.
    pub removed: &'static str,
    pub inserted: &'static str,
    /// A short name for the table.
    pub summary: &'static str,
}

static FIRST_CHANGE: TrackedChange = TrackedChange {
    author: AgentId::Writer,
    removed: "a button",
    inserted: "an Export button in the invoices table",
    summary: "Names where the button lives",
};

static SECOND_CHANGE: TrackedChange = TrackedChange {
    author: AgentId::Writer,
    removed: "",
    inserted: " within the first month",
    summary: "Adds a deadline to the measure",
};

pub fn change_of(id: ChangeId) -> &'static TrackedChange {
    match id {
        ChangeId::C1 => &FIRST_CHANGE,
        ChangeId::C2 => &SECOND_CHANGE,
    }
}

pub const CHANGE_ORDER: [ChangeId; 2] = [ChangeId::C1, ChangeId::C2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParagraphId {
    Problem,
    Proposal,
    Measure,
}

impl ParagraphId {
    pub fn key(self) -> &'static str {
        match self {
            Self::Problem => "problem",
            Self::Proposal => "proposal",
            Self::Measure => "measure",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Segment {
    Text(&'static str),
    Change(ChangeId),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Paragraph {
    pub id: ParagraphId,
    pub heading: &'static str,
    pub segments: &'static [Segment],
}

pub static PARAGRAPHS: [Paragraph; 3] = [
    Paragraph {
        id: ParagraphId::Problem,
        heading: "Problem",
        segments: &[Segment::Text(
            "Finance teams copy invoices into a spreadsheet by hand at the end of every month. It takes hours and the totals drift from what the app shows.",
        )],
    },
    Paragraph {
        id: ParagraphId::Proposal,
        heading: "Proposal",
        segments: &[
            Segment::Text("Add "),
            Segment::Change(ChangeId::C1),
            Segment::Text(
                " that downloads what the current filters show, with dates in ISO format and amounts in the invoice currency.",
            ),
        ],
    },
    Paragraph {
        id: ParagraphId::Measure,
        heading: "Success measure",
        segments: &[
            Segment::Text("Half of the accounts with a finance seat use the export"),
            Segment::Change(ChangeId::C2),
            Segment::Text("."),
        ],
    },
];

pub struct Comment {
    pub author: AgentId,
    pub paragraph: ParagraphId,
    pub text: &'static str,
    pub summary: &'static str,
}

pub const COMMENT: Comment = Comment {
    author: AgentId::Reviewer,
    paragraph: ParagraphId::Problem,
    text: "Which finance teams did we ask? A number here would make the case.",
    summary: "Asks for a source on the problem",
};

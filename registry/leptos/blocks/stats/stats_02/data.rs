pub struct Section {
    pub label: &'static str,
    pub mission: &'static str,
    pub note: &'static str,
}

pub const SECTION: Section = Section {
    label: "Results",
    mission: "We write the first draft of every reply, so people spend their week on the judgment calls.",
    note: "Every figure here is illustrative",
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ResultId {
    Handoff,
    Reply,
    Hours,
}

pub struct Result {
    #[allow(dead_code, reason = "React reads it, this flavour does not")]
    pub id: ResultId,
    pub value: f64,
    pub fraction_digits: i32,
    pub suffix: &'static str,
    pub label: &'static str,
    pub compare: &'static str,
}

pub const RESULTS: &[Result] = &[
    Result {
        id: ResultId::Handoff,
        value: 62.0,
        fraction_digits: 0,
        suffix: "%",
        label: "Fewer tickets handed over",
        compare: "Compared with the quarter before the agents",
    },
    Result {
        id: ResultId::Reply,
        value: 3.4,
        fraction_digits: 1,
        suffix: "×",
        label: "Faster first reply",
        compare: "Compared with a queue answered only by people",
    },
    Result {
        id: ResultId::Hours,
        value: 38.0,
        fraction_digits: 0,
        suffix: " h",
        label: "Saved every week",
        compare: "Compared with the hours spent drafting by hand",
    },
];

pub struct Score {
    pub value: i32,
    pub title: &'static str,
    pub period: &'static str,
    pub caption: &'static str,
}

pub const SCORE: Score = Score {
    value: 87,
    title: "Draft quality",
    period: "Last 30 days",
    caption: "Drafts sent as written, weighted by how much was edited",
};

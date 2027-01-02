#[derive(Clone)]
pub struct Section {
    pub label: &'static str,
    pub title: &'static str,
    pub lead: &'static str,
    pub figures: &'static str,
}

pub const SECTION: Section = Section {
    label: "What a run looks like",
    title: "Five parts of one agent run, working",
    lead: "Each tile is the control itself, following the same run: the prompt, the plan, the decision, the context and the cost.",
    figures: "Illustrative figures",
};

pub const PROMPT_TEXT: &str = "Reconcile March invoices against the bank export";

#[derive(Clone)]
pub struct Prompt {
    pub label: &'static str,
    pub placeholder: &'static str,
}

pub const PROMPT: Prompt = Prompt {
    label: "Ask Ledgerfinch",
    placeholder: "Describe the job in plain words",
};

pub const PLAN_STEPS: &[&str] = &[
    "Read the bank export",
    "Match invoices to payments",
    "Flag what does not match",
    "Post the matches to the ledger",
];

#[derive(Clone)]
pub struct Approval {
    pub title: &'static str,
    pub detail: &'static str,
}

pub const APPROVAL: Approval = Approval {
    title: "Post 38 matches to the ledger",
    detail: "Writes to the March ledger. Nothing is posted until you answer.",
};

pub const CONTEXT_LIMIT_TOKENS: i32 = 32000;

pub const BUDGET_USD: f64 = 0.25;

#[derive(Clone)]
pub struct TileCopy {
    pub title: &'static str,
    pub text: &'static str,
}

pub struct Tiles {
    pub prompt: TileCopy,
    pub plan: TileCopy,
    pub approval: TileCopy,
    pub context: TileCopy,
    pub cost: TileCopy,
}

pub const TILES: Tiles = Tiles {
    prompt: TileCopy {
        title: "Ask in plain words",
        text: "The tray under the prompt says what the agent is reading before it plans.",
    },
    plan: TileCopy {
        title: "See the plan tick",
        text: "Each step marks itself done, so you know where the run is without opening a log.",
    },
    approval: TileCopy {
        title: "Decide before it writes",
        text: "Anything that changes your books waits for an answer first.",
    },
    context: TileCopy {
        title: "Watch the context fill",
        text: "The ring shows how much the agent holds, so a long run holds no surprise.",
    },
    cost: TileCopy {
        title: "Follow the cost",
        text: "The figure rolls with every call and stays under the budget you set.",
    },
};

/// The event that starts a rule, as the value of its select.
pub type TriggerId = &'static str;

/// What a condition tests, as the value of its select.
pub type FieldId = &'static str;

/// How a condition compares, as the value of its select.
pub type OperatorId = &'static str;

/// Whether every condition must hold, or one is enough.
pub type MatchMode = &'static str;

/// What an action does, as the value of its select.
pub type ActionKind = &'static str;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ValueKind {
    Amount,
    Choice,
    Text,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TargetKind {
    Person,
    Channel,
}

/// One option of a select: the value it holds and the text it shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Choice {
    pub value: &'static str,
    pub label: &'static str,
}

pub struct Trigger {
    pub value: TriggerId,
    pub label: &'static str,
    /// How the trigger reads inside the rule sentence.
    pub phrase: &'static str,
}

pub struct FieldDefinition {
    pub id: FieldId,
    pub label: &'static str,
    /// How the field reads inside the rule sentence: "the amount".
    pub noun: &'static str,
    pub kind: ValueKind,
    pub operators: &'static [Choice],
    pub choices: &'static [Choice],
    pub default_value: &'static str,
}

pub struct ActionDefinition {
    pub kind: ActionKind,
    pub label: &'static str,
    pub target: Option<TargetKind>,
}

#[derive(Clone, PartialEq)]
pub struct Condition {
    pub id: String,
    pub field: FieldId,
    pub operator: OperatorId,
    pub value: String,
}

#[derive(Clone, PartialEq)]
pub struct Action {
    pub id: String,
    pub kind: ActionKind,
    pub target: String,
}

#[derive(Clone, PartialEq)]
pub struct Rule {
    pub trigger: TriggerId,
    pub match_mode: MatchMode,
    pub conditions: Vec<Condition>,
    pub actions: Vec<Action>,
}

pub const RULE_NAME: &str = "Large card payments need a receipt";

pub const WORKSPACE_LINE: &str = "Spending rules · Fernhollow Studio";

pub const TRIGGERS: &[Trigger] = &[
    Trigger {
        value: "card-payment",
        label: "A card payment is made",
        phrase: "a card payment is made",
    },
    Trigger {
        value: "expense-submitted",
        label: "An expense is submitted",
        phrase: "an expense is submitted",
    },
    Trigger {
        value: "refund-requested",
        label: "A refund is requested",
        phrase: "a refund is requested",
    },
];

pub const MATCH_MODES: &[Choice] = &[
    Choice {
        value: "all",
        label: "All",
    },
    Choice {
        value: "any",
        label: "Any",
    },
];

const AMOUNT_OPERATORS: &[Choice] = &[
    Choice {
        value: "over",
        label: "is over",
    },
    Choice {
        value: "under",
        label: "is under",
    },
];

const CHOICE_OPERATORS: &[Choice] = &[
    Choice {
        value: "is",
        label: "is",
    },
    Choice {
        value: "is-not",
        label: "is not",
    },
];

const TEXT_OPERATORS: &[Choice] = &[Choice {
    value: "contains",
    label: "contains",
}];

pub const FIELDS: &[FieldDefinition] = &[
    FieldDefinition {
        id: "amount",
        label: "Amount",
        noun: "the amount",
        kind: ValueKind::Amount,
        operators: AMOUNT_OPERATORS,
        choices: &[],
        default_value: "100",
    },
    FieldDefinition {
        id: "category",
        label: "Category",
        noun: "the category",
        kind: ValueKind::Choice,
        operators: CHOICE_OPERATORS,
        choices: &[
            Choice {
                value: "travel",
                label: "Travel",
            },
            Choice {
                value: "meals",
                label: "Meals",
            },
            Choice {
                value: "software",
                label: "Software",
            },
            Choice {
                value: "equipment",
                label: "Equipment",
            },
            Choice {
                value: "office",
                label: "Office supplies",
            },
        ],
        default_value: "travel",
    },
    FieldDefinition {
        id: "team",
        label: "Team",
        noun: "the team",
        kind: ValueKind::Choice,
        operators: CHOICE_OPERATORS,
        choices: &[
            Choice {
                value: "design",
                label: "Design",
            },
            Choice {
                value: "engineering",
                label: "Engineering",
            },
            Choice {
                value: "sales",
                label: "Sales",
            },
            Choice {
                value: "operations",
                label: "Operations",
            },
        ],
        default_value: "sales",
    },
    FieldDefinition {
        id: "merchant",
        label: "Merchant",
        noun: "the merchant",
        kind: ValueKind::Text,
        operators: TEXT_OPERATORS,
        choices: &[],
        default_value: "",
    },
];

pub const ACTIONS: &[ActionDefinition] = &[
    ActionDefinition {
        kind: "require-receipt",
        label: "Require a receipt",
        target: None,
    },
    ActionDefinition {
        kind: "ask-approval",
        label: "Ask for approval",
        target: Some(TargetKind::Person),
    },
    ActionDefinition {
        kind: "flag-review",
        label: "Flag for review",
        target: None,
    },
    ActionDefinition {
        kind: "post-channel",
        label: "Post in a channel",
        target: Some(TargetKind::Channel),
    },
    ActionDefinition {
        kind: "decline-payment",
        label: "Decline the payment",
        target: None,
    },
];

pub const PERSON_TARGETS: &[Choice] = &[
    Choice {
        value: "rosa",
        label: "Rosa Ilunga",
    },
    Choice {
        value: "tomas",
        label: "Tomás Reyes",
    },
    Choice {
        value: "amara",
        label: "Amara Diallo",
    },
    Choice {
        value: "jonas",
        label: "Jonas Weber",
    },
];

pub const CHANNEL_TARGETS: &[Choice] = &[
    Choice {
        value: "finance",
        label: "#finance",
    },
    Choice {
        value: "ops-alerts",
        label: "#ops-alerts",
    },
    Choice {
        value: "team-leads",
        label: "#team-leads",
    },
];

/// The rule the page opens on, which is also the last one saved.
pub fn initial_rule() -> Rule {
    Rule {
        trigger: "card-payment",
        match_mode: "all",
        conditions: vec![
            Condition {
                id: "condition-1".to_string(),
                field: "amount",
                operator: "over",
                value: "75".to_string(),
            },
            Condition {
                id: "condition-2".to_string(),
                field: "category",
                operator: "is-not",
                value: "software".to_string(),
            },
        ],
        actions: vec![
            Action {
                id: "action-1".to_string(),
                kind: "require-receipt",
                target: String::new(),
            },
            Action {
                id: "action-2".to_string(),
                kind: "ask-approval",
                target: "rosa".to_string(),
            },
        ],
    }
}

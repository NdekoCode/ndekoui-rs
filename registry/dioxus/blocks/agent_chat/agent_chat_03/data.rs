pub const PROMPT: &str =
    "When a customer reports a bug, open an issue and tell the support channel";

pub const READY_LINE: &str = "Drafted. Check the three cards, change what you like, then run it.";

pub const LIVE_LINE: &str =
    "The rule is live. The next bug report opens an issue and posts to #support.";

pub const CHECK_LABELS: [&str; 3] = [
    "Understood the request",
    "Found the Support project",
    "Drafted the rule",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FieldId {
    When,
    If,
    Then,
    Title,
    Team,
    Channel,
    Post,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CardId {
    Rule,
    Issue,
    Post,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardField {
    pub id: FieldId,
    pub label: &'static str,
}

pub const CARD_ORDER: [CardId; 3] = [CardId::Rule, CardId::Issue, CardId::Post];

const RULE_FIELDS: [CardField; 3] = [
    CardField {
        id: FieldId::When,
        label: "When",
    },
    CardField {
        id: FieldId::If,
        label: "If",
    },
    CardField {
        id: FieldId::Then,
        label: "Then",
    },
];

const ISSUE_FIELDS: [CardField; 2] = [
    CardField {
        id: FieldId::Title,
        label: "Title",
    },
    CardField {
        id: FieldId::Team,
        label: "Team",
    },
];

const POST_FIELDS: [CardField; 2] = [
    CardField {
        id: FieldId::Channel,
        label: "Channel",
    },
    CardField {
        id: FieldId::Post,
        label: "Message",
    },
];

pub fn card_fields_of(card: CardId) -> &'static [CardField] {
    match card {
        CardId::Rule => &RULE_FIELDS,
        CardId::Issue => &ISSUE_FIELDS,
        CardId::Post => &POST_FIELDS,
    }
}

pub fn field_text_of(id: FieldId) -> &'static str {
    match id {
        FieldId::When => "A customer reports a bug",
        FieldId::If => "The message describes something broken",
        FieldId::Then => "Open an issue and post to #support",
        FieldId::Title => "Bug from {customer}: {summary}",
        FieldId::Team => "Support",
        FieldId::Channel => "#support",
        FieldId::Post => "New bug from {customer}. Tracked in {issue}.",
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IssueLabel {
    pub name: &'static str,
    pub color: &'static str,
}

pub const ISSUE_LABELS: [IssueLabel; 2] = [
    IssueLabel {
        name: "Bug",
        color: "var(--destructive)",
    },
    IssueLabel {
        name: "From support",
        color: "var(--muted-foreground)",
    },
];

/// An invented workspace: it has no mark, so it wears a drawn initial.
pub const WORKSPACE_NAME: &str = "Harbour chat";

pub fn typed_length_of(card: CardId) -> usize {
    let fields = card_fields_of(card);
    let lengths = fields.iter().map(|field| field_text_of(field.id).len());
    lengths.sum()
}

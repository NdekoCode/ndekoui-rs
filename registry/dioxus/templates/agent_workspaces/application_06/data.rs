use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::brand_logos::BrandSlug;

pub struct Brand {
    pub name: &'static str,
}

pub const BRAND: Brand = Brand { name: "Ferrowick" };

pub struct Agent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

pub const OPERATOR: Agent = Agent {
    name: "Operator",
    series: SeriesSlot::Four,
};

pub const LIVE_ID: &str = "live";

pub const LIVE_TITLE: &str = "Unpaid invoices, March";

pub const NEW_SESSION_TITLE: &str = "New session";

pub const NEW_ID: &str = "new";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Day {
    Today,
    Yesterday,
    EarlierThisWeek,
}

impl Day {
    pub fn label(self) -> &'static str {
        match self {
            Self::Today => "Today",
            Self::Yesterday => "Yesterday",
            Self::EarlierThisWeek => "Earlier this week",
        }
    }
}

pub const DAYS: [Day; 3] = [Day::Today, Day::Yesterday, Day::EarlierThisWeek];

pub struct PastSession {
    pub id: &'static str,
    pub day: Day,
    pub title: &'static str,
    pub prompt: &'static str,
    pub summary: &'static str,
}

/// Invented sessions of an invented company. They open as read-only
/// summaries.
pub const PAST_SESSIONS: &[PastSession] = &[
    PastSession {
        id: "stock",
        day: Day::Today,
        title: "Stock count, Kinshasa depot",
        prompt: "Compare this week stock count with last week for the Kinshasa depot.",
        summary: "Eleven items moved by more than 5%. Cooking oil and rice account for most of it, and both match a delivery on Tuesday.",
    },
    PastSession {
        id: "drafts",
        day: Day::Today,
        title: "Reminder drafts",
        prompt: "Draft a polite reminder for a customer who is 10 days late.",
        summary: "The draft is short, names the invoice and offers two ways to pay. It is saved in Notion under Templates.",
    },
    PastSession {
        id: "goma",
        day: Day::Yesterday,
        title: "Goma supplier call notes",
        prompt: "Turn my notes from the Goma supplier call into three actions.",
        summary: "Confirm the November price, ask for the delivery calendar and send the signed order by Friday.",
    },
    PastSession {
        id: "prices",
        day: Day::Yesterday,
        title: "Price list for Lubumbashi",
        prompt: "Update the Lubumbashi price list with the new rice price.",
        summary: "Rice is now 38 USD for a 25 kg bag. The sheet marks the change and keeps the old price in a note.",
    },
    PastSession {
        id: "close",
        day: Day::EarlierThisWeek,
        title: "Quarter close checklist",
        prompt: "Build a checklist for closing the quarter in all three depots.",
        summary: "Nine steps, grouped by depot. Each has an owner and a date, and the last one is the review on 30 November.",
    },
    PastSession {
        id: "onboarding",
        day: Day::EarlierThisWeek,
        title: "Onboarding emails",
        prompt: "Rewrite the three onboarding emails so each asks for one thing.",
        summary: "Each email now asks for one action: confirm the account, add a depot, invite a colleague.",
    },
    PastSession {
        id: "trucks",
        day: Day::EarlierThisWeek,
        title: "Truck maintenance schedule",
        prompt: "List which trucks are due for maintenance this month.",
        summary: "Four of the nine trucks are due. Two are at the Lubumbashi depot, and the oldest is 6,000 km past its service.",
    },
];

pub fn past_session_of(id: &str) -> &'static PastSession {
    let found = PAST_SESSIONS.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&PAST_SESSIONS[0])
}

/// How hard the agent thinks, from 1 to 5.
pub type Effort = u8;

pub const EFFORTS: [Effort; 5] = [1, 2, 3, 4, 5];

pub const EFFORT_WORDS: [&str; 5] = ["Minimal", "Low", "Medium", "High", "Maximum"];

pub const STARTING_EFFORT: Effort = 3;

pub fn effort_word_of(effort: Effort) -> &'static str {
    match effort {
        1 => "Minimal",
        2 => "Low",
        4 => "High",
        5 => "Maximum",
        _ => "Medium",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToolId {
    GoogleDrive,
    Notion,
    WhatsApp,
    Gmail,
    Linear,
}

pub struct ToolOption {
    pub id: ToolId,
    pub name: &'static str,
    pub brand: BrandSlug,
}

pub const TOOLS: &[ToolOption] = &[
    ToolOption {
        id: ToolId::GoogleDrive,
        name: "Google Drive",
        brand: BrandSlug::GoogleDrive,
    },
    ToolOption {
        id: ToolId::Notion,
        name: "Notion",
        brand: BrandSlug::Notion,
    },
    ToolOption {
        id: ToolId::WhatsApp,
        name: "WhatsApp",
        brand: BrandSlug::WhatsApp,
    },
    ToolOption {
        id: ToolId::Gmail,
        name: "Gmail",
        brand: BrandSlug::Gmail,
    },
    ToolOption {
        id: ToolId::Linear,
        name: "Linear",
        brand: BrandSlug::Linear,
    },
];

pub fn tool_of(id: ToolId) -> &'static ToolOption {
    let found = TOOLS.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&TOOLS[0])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SkillId {
    Reconcile,
    Polite,
    Summarise,
}

pub struct SkillOption {
    pub id: SkillId,
    pub name: &'static str,
    pub hint: &'static str,
}

pub const SKILLS: &[SkillOption] = &[
    SkillOption {
        id: SkillId::Reconcile,
        name: "Reconcile payments",
        hint: "Match payments to invoices",
    },
    SkillOption {
        id: SkillId::Polite,
        name: "Polite tone",
        hint: "Short, warm, no pressure",
    },
    SkillOption {
        id: SkillId::Summarise,
        name: "Summarise a thread",
        hint: "Keep decisions only",
    },
];

pub fn skill_of(id: SkillId) -> &'static SkillOption {
    let found = SKILLS.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&SKILLS[0])
}

pub const DEMO_TOOLS: [ToolId; 3] = [ToolId::GoogleDrive, ToolId::Notion, ToolId::WhatsApp];

pub const DEMO_SKILL: SkillId = SkillId::Reconcile;

pub const DEMO_EFFORT: Effort = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentKind {
    Photo,
    File,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Attachment {
    pub id: String,
    pub kind: AttachmentKind,
    pub name: String,
    pub bytes: u64,
}

pub fn demo_photo() -> Attachment {
    Attachment {
        id: "demo-photo".to_string(),
        kind: AttachmentKind::Photo,
        name: "depot-whiteboard.jpg".to_string(),
        bytes: 1_800_000,
    }
}

pub fn demo_file() -> Attachment {
    Attachment {
        id: "demo-file".to_string(),
        kind: AttachmentKind::File,
        name: "invoices-march.csv".to_string(),
        bytes: 48_200,
    }
}

pub const MAX_ATTACHMENTS: usize = 4;

pub const MAX_QUEUED: usize = 3;

pub const FULL_HINT: &str = "4 files fit in one message. Remove one to add another";

pub const QUEUE_FULL_HINT: &str = "3 messages are already waiting. Remove one to queue another";

pub const QUESTION: &str = "Which invoices from the Kinshasa and Goma depots are still unpaid? Draft a reminder for each customer.";

pub const FOLLOW_UP: &str = "Share the list with the finance team";

pub const FOLLOW_UP_REPLY: &str =
    "This demonstration plays one scripted session. Replay it to watch it again.";

pub const THOUGHT: &str = "I need the March invoices, the payments that came in and a contact for each customer. A reminder is a message to a customer, so I will ask before anything is sent.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeedId {
    Unpaid,
    Share,
    Canned,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StepId {
    Invoices,
    Match,
    Contacts,
    Reminders,
    Share,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepKind {
    Tool,
    Skill,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultKind {
    Invoices,
    Shared,
}

pub struct StepSeed {
    pub id: StepId,
    pub kind: StepKind,
    pub title: &'static str,
    pub detail: &'static str,
    pub done_summary: &'static str,
    pub brand: Option<BrandSlug>,
    pub product: Option<&'static str>,
    pub input: &'static str,
    pub output: &'static str,
    pub usd: f64,
    pub result: Option<ResultKind>,
}

pub struct TurnSeed {
    pub id: SeedId,
    pub thought: Option<&'static str>,
    pub steps: &'static [StepSeed],
    pub answer: &'static str,
}

const UNPAID_STEPS: &[StepSeed] = &[
    StepSeed {
        id: StepId::Invoices,
        kind: StepKind::Tool,
        title: "Read invoices-march.csv",
        detail: "Three depots, one row per invoice",
        done_summary: "212 invoices read",
        brand: Some(BrandSlug::GoogleDrive),
        product: Some("Google Drive"),
        input: "file: invoices-march.csv",
        output: "212 rows, 3 depots, 5 columns",
        usd: 0.011,
        result: None,
    },
    StepSeed {
        id: StepId::Match,
        kind: StepKind::Skill,
        title: "Match payments to invoices",
        detail: "Reconcile payments skill",
        done_summary: "7 invoices have no payment",
        brand: None,
        product: None,
        input: "skill: Reconcile payments",
        output: "205 matched, 7 unpaid, 4,310 USD",
        usd: 0.016,
        result: Some(ResultKind::Invoices),
    },
    StepSeed {
        id: StepId::Contacts,
        kind: StepKind::Tool,
        title: "Look up the customers",
        detail: "The customer contacts page",
        done_summary: "7 contacts found",
        brand: Some(BrandSlug::Notion),
        product: Some("Notion"),
        input: "page: Customer contacts",
        output: "7 numbers, 7 preferred names",
        usd: 0.009,
        result: None,
    },
    StepSeed {
        id: StepId::Reminders,
        kind: StepKind::Tool,
        title: "Send the reminders",
        detail: "Seven messages, one per customer",
        done_summary: "7 reminders sent",
        brand: Some(BrandSlug::WhatsApp),
        product: Some("WhatsApp"),
        input: "messages: 7",
        output: "7 delivered",
        usd: 0.007,
        result: None,
    },
];

const SHARE_STEPS: &[StepSeed] = &[StepSeed {
    id: StepId::Share,
    kind: StepKind::Tool,
    title: "Share unpaid-march.xlsx",
    detail: "With the finance team",
    done_summary: "Shared with 3 people",
    brand: Some(BrandSlug::GoogleDrive),
    product: Some("Google Drive"),
    input: "file: unpaid-march.xlsx, people: 3",
    output: "3 invitations sent, comment access",
    usd: 0.006,
    result: Some(ResultKind::Shared),
}];

const SEEDS: &[TurnSeed] = &[
    TurnSeed {
        id: SeedId::Unpaid,
        thought: Some(THOUGHT),
        steps: UNPAID_STEPS,
        answer: "7 invoices from Kinshasa and Goma are still unpaid, 4,310 USD in total. I sent each customer a reminder on WhatsApp and kept the list in the card above.",
    },
    TurnSeed {
        id: SeedId::Share,
        thought: None,
        steps: SHARE_STEPS,
        answer: "The list is shared with the finance team. They can comment on it, and the reminders stay with you.",
    },
    TurnSeed {
        id: SeedId::Canned,
        thought: None,
        steps: &[],
        answer: FOLLOW_UP_REPLY,
    },
];

pub fn seed_of(id: SeedId) -> &'static TurnSeed {
    let found = SEEDS.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&SEEDS[2])
}

pub fn step_seed_of(id: StepId) -> &'static StepSeed {
    for seed in SEEDS {
        let found = seed.steps.iter().find(|candidate| candidate.id == id);
        if let Some(step) = found {
            return step;
        }
    }
    &UNPAID_STEPS[0]
}

pub const THOUGHT_USD: f64 = 0.004;

pub const ANSWER_USD: f64 = 0.005;

/// Thinking harder costs more: the price of a step follows the effort it
/// was asked at.
pub fn effort_rate_of(effort: Effort) -> f64 {
    match effort {
        1 => 0.5,
        2 => 0.75,
        4 => 1.4,
        5 => 1.9,
        _ => 1.0,
    }
}

pub struct Person {
    pub name: &'static str,
    pub role: &'static str,
}

pub struct Invoice {
    pub customer: &'static str,
    pub depot: &'static str,
    pub amount_usd: f64,
    pub days_late: u32,
}

/// Invented customers and amounts. The figures are illustrative.
pub const UNPAID: &[Invoice] = &[
    Invoice {
        customer: "Patrick Mbuyi",
        depot: "Kinshasa",
        amount_usd: 640.0,
        days_late: 12,
    },
    Invoice {
        customer: "Chantal Kabeya",
        depot: "Goma",
        amount_usd: 415.0,
        days_late: 9,
    },
    Invoice {
        customer: "Joël Mukendi",
        depot: "Kinshasa",
        amount_usd: 1280.0,
        days_late: 21,
    },
];

pub struct UnpaidTotal {
    pub count: usize,
    pub usd: f64,
}

pub const UNPAID_TOTAL: UnpaidTotal = UnpaidTotal {
    count: 7,
    usd: 4310.0,
};

pub const FINANCE_TEAM: &[Person] = &[
    Person {
        name: "Amani Tshibola",
        role: "Finance lead, Kinshasa",
    },
    Person {
        name: "Odette Banza",
        role: "Accounts, Lubumbashi",
    },
    Person {
        name: "Reuben Kalala",
        role: "Accounts, Goma",
    },
];

pub const REMINDER_PREVIEW: &str = "Hello Patrick, invoice 2041 for 640 USD is 12 days past its date. You can settle it by mobile money or at the depot. Thank you.";

pub const REQUEST_RECIPIENTS: &[Person] = &[
    Person {
        name: "Patrick Mbuyi",
        role: "Kinshasa",
    },
    Person {
        name: "Chantal Kabeya",
        role: "Goma",
    },
];

pub const DECLINED_LINE: &str = "Nothing was sent. The list of unpaid invoices stays above";

pub const SENT_LINE: &str = "7 reminders sent on WhatsApp";

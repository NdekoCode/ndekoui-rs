use crate::components::lib::agent_run::{
    ApprovalRequest, ApprovalStatus, PlanStep, RiskLevel, StepStatus,
};
use crate::components::lib::brand_logos::BrandSlug;

pub const PROMPT: &str =
    "Which accounts are at risk this quarter? Email the owner of the biggest one.";

pub const CONVERSATION_TITLE: &str = "Renewals at risk";

/// The person who asks.
pub const PERSON_NAME: &str = "Lena Brandt";

/// A source the assistant reads, with the product it lives in.
pub struct Source {
    pub id: &'static str,
    pub brand: BrandSlug,
    pub product: &'static str,
    pub title: &'static str,
}

pub const SOURCES: &[Source] = &[
    Source {
        id: "sheet",
        brand: BrandSlug::GoogleDrive,
        product: "Google Drive",
        title: "Renewals Q3",
    },
    Source {
        id: "playbook",
        brand: BrandSlug::Notion,
        product: "Notion",
        title: "Renewal playbook",
    },
    Source {
        id: "account",
        brand: BrandSlug::HubSpot,
        product: "HubSpot",
        title: "Meridian Foods",
    },
];

pub const ANSWER: &str = "Three accounts are at risk this quarter. Meridian Foods is the biggest: fewer of its people sign in each week since June and its renewal is due on 28 September. Tallis Freight and Okapi Studio follow, both with support tickets left unanswered. I drafted a check-in for Ines Okafor, who owns the Meridian Foods account.";

pub const SENT_LINE: &str = "Sent to Ines. Her reply will show up in this conversation.";

pub const DENIED_LINE: &str = "Nothing was sent. The draft stays in Gmail if you want it later.";

pub const FOLLOW_UP_REPLY: &str =
    "This demonstration plays one scripted run. Replay it to watch it again.";

fn upcoming(id: &str, title: &str) -> PlanStep {
    PlanStep {
        id: id.to_string(),
        title: title.to_string(),
        status: StepStatus::Upcoming,
        ..PlanStep::default()
    }
}

pub fn plan() -> Vec<PlanStep> {
    vec![
        upcoming("read", "Read the renewals sheet"),
        upcoming("find", "Find the accounts at risk"),
        upcoming("draft", "Draft the check-in email"),
        upcoming("send", "Send it to the owner"),
    ]
}

/// The mark of the product behind each tool, by tool name.
pub fn call_brand_of(tool: &str) -> Option<BrandSlug> {
    match tool {
        "read_sheet" => Some(BrandSlug::GoogleDrive),
        "search_pages" => Some(BrandSlug::Notion),
        "get_account" => Some(BrandSlug::HubSpot),
        "send_email" => Some(BrandSlug::Gmail),
        _ => None,
    }
}

/// The email the assistant asks to send.
pub struct Email {
    pub to: &'static str,
    pub subject: &'static str,
    pub body: &'static str,
}

pub const EMAIL: Email = Email {
    to: "ines.okafor@meridianfoods.example",
    subject: "A quick check-in before your renewal",
    body: "Hi Ines, fewer people on your team have signed in lately. Could we find 20 minutes this week to see what would help?",
};

pub const SEND_APPROVAL_ID: &str = "send-email";

pub fn send_approval() -> ApprovalRequest {
    ApprovalRequest {
        id: SEND_APPROVAL_ID.to_string(),
        title: "Send this email from your Gmail".to_string(),
        risk: RiskLevel::Medium,
        status: ApprovalStatus::Pending,
        detail: Some(EMAIL.subject.to_string()),
        ..ApprovalRequest::default()
    }
}

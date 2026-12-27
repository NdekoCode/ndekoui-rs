pub const PRODUCT_NAME: &str = "Drizzlewick";

pub const WORK_MS: u64 = 1000;

pub const RESEND_SECONDS: u32 = 20;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    Forgot,
    Sent,
    Choose,
    Done,
}

impl Stage {
    pub fn key(self) -> &'static str {
        match self {
            Self::Forgot => "forgot",
            Self::Sent => "sent",
            Self::Choose => "choose",
            Self::Done => "done",
        }
    }
}

pub const JOURNEY: [(Stage, &str); 4] = [
    (Stage::Forgot, "Ask for a link"),
    (Stage::Sent, "Open the email"),
    (Stage::Choose, "Choose a password"),
    (Stage::Done, "All set"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct OldMail {
    pub sender: &'static str,
    pub subject: &'static str,
    pub time: &'static str,
}

pub const OLD_MAILS: [OldMail; 3] = [
    OldMail {
        sender: "Maren Tolliver",
        subject: "Rain radar for the weekend",
        time: "08:40",
    },
    OldMail {
        sender: "Allotment Office",
        subject: "Your plot is renewed",
        time: "Yesterday",
    },
    OldMail {
        sender: "Bram Okeley",
        subject: "Photos from the walk",
        time: "Monday",
    },
];

pub fn sent_line_of(sent_count: u32) -> &'static str {
    if sent_count > 1 {
        return "We sent a new link. Only the newest one works.";
    }
    "The link works once and lasts 30 minutes."
}

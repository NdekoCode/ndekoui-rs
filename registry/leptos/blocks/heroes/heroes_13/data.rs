use crate::components::lib::brand_logos::BrandSlug;

pub const CHAT_ANCHOR: &str = "chat";

pub const ABILITIES_ANCHOR: &str = "abilities";

pub struct Hero {
    pub eyebrow: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub primary_action: &'static str,
    /// `#` and `CHAT_ANCHOR`.
    pub primary_href: &'static str,
    pub secondary_action: &'static str,
    /// `#` and `ABILITIES_ANCHOR`.
    pub secondary_href: &'static str,
}

pub const HERO: Hero = Hero {
    eyebrow: "An assistant for your day",
    title: "Your day in one thread, handled by an assistant that asks first",
    description: "Tell Murmura what you need in plain words. It reads your calendar, mail and notes, does the small things, and waits for your yes before anything leaves your account.",
    primary_action: "Start free",
    primary_href: "#chat",
    secondary_action: "Watch it work",
    secondary_href: "#abilities",
};

pub struct SectionCopy {
    pub title: &'static str,
    pub description: &'static str,
}

pub const CHAT_SECTION: SectionCopy = SectionCopy {
    title: "Ask it the way you would ask a colleague",
    description: "Move a meeting, find a number, check what you promised. This sample plays on its own, and a click or a key hands it to you.",
};

pub const PERSON_NAME: &str = "Naomi Kabeya";

pub const ASSISTANT_NAME: &str = "Murmura";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExchangeId {
    Move,
    Friday,
    Promises,
    Fallback,
}

pub struct ToolLine {
    pub brand: BrandSlug,
    pub label: &'static str,
}

pub struct Exchange {
    pub prompt: &'static str,
    pub tools: &'static [ToolLine],
    pub answer: &'static str,
}

const MOVE: Exchange = Exchange {
    prompt: "Move my Thursday call with Lisanga to Friday and let Dieudonné know",
    tools: &[
        ToolLine {
            brand: BrandSlug::GoogleCalendar,
            label: "Checked Thursday and Friday",
        },
        ToolLine {
            brand: BrandSlug::Gmail,
            label: "Wrote a note to Dieudonné",
        },
    ],
    answer: "Done. The call with Lisanga now starts Friday at 10:00, when you are both free. I wrote a short note to Dieudonné and left it in your drafts, so nothing has been sent.",
};

const FRIDAY: Exchange = Exchange {
    prompt: "What is on my plate on Friday?",
    tools: &[
        ToolLine {
            brand: BrandSlug::GoogleCalendar,
            label: "Read Friday",
        },
        ToolLine {
            brand: BrandSlug::Notion,
            label: "Opened your task list",
        },
    ],
    answer: "Three things. The call with Lisanga at 10:00, the quote for Ines Okafor due at noon, and the school pickup at 16:30. The quote fits between the call and lunch.",
};

const PROMISES: Exchange = Exchange {
    prompt: "What did I promise this week?",
    tools: &[
        ToolLine {
            brand: BrandSlug::Gmail,
            label: "Read your sent mail",
        },
        ToolLine {
            brand: BrandSlug::GoogleDrive,
            label: "Found the contract",
        },
    ],
    answer: "Four promises. The quote to Ines by Friday, a review of the contract for Dieudonné, a call to your sister on Sunday, and the weekly report on Wednesday. Two are done and two are still open.",
};

const FALLBACK: Exchange = Exchange {
    prompt: "",
    tools: &[],
    answer: "This is a sample conversation, so I only know the three questions on the chips below. Pick one and watch what I do.",
};

/// `EXCHANGES[id]`.
pub fn exchange_of(id: ExchangeId) -> &'static Exchange {
    match id {
        ExchangeId::Move => &MOVE,
        ExchangeId::Friday => &FRIDAY,
        ExchangeId::Promises => &PROMISES,
        ExchangeId::Fallback => &FALLBACK,
    }
}

pub const DEMO_EXCHANGE_ID: ExchangeId = ExchangeId::Move;

pub struct Suggestion {
    pub exchange_id: ExchangeId,
    pub label: &'static str,
}

pub static SUGGESTIONS: [Suggestion; 3] = [
    Suggestion {
        exchange_id: ExchangeId::Friday,
        label: "What is on my plate on Friday?",
    },
    Suggestion {
        exchange_id: ExchangeId::Promises,
        label: "What did I promise this week?",
    },
    Suggestion {
        exchange_id: ExchangeId::Move,
        label: "Move my Thursday call to Friday",
    },
];

pub const ABILITIES_SECTION: SectionCopy = SectionCopy {
    title: "Three things it does while you do something else",
    description: "Each one runs below on sample data, so you see what happens before you hand it anything real.",
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbilityId {
    Plan,
    Draft,
    Promises,
}

pub struct Ability {
    pub id: AbilityId,
    pub title: &'static str,
    pub description: &'static str,
    pub link_label: &'static str,
}

pub static ABILITIES: [Ability; 3] = [
    Ability {
        id: AbilityId::Plan,
        title: "Keeps the day from colliding",
        description: "When a new event lands on top of another one, Murmura looks for a free slot for the one that can move, checks the other person’s calendar, and tells you what it changed.",
        link_label: "How planning works",
    },
    Ability {
        id: AbilityId::Draft,
        title: "Drafts the reply, you press send",
        description: "It reads the message, writes an answer in your voice and leaves it for you. Nothing goes out of your outbox until you say so.",
        link_label: "How drafts are kept",
    },
    Ability {
        id: AbilityId::Promises,
        title: "Remembers what you promised",
        description: "Say you will send the quote by Friday anywhere in your day and it lands on one short list with a date. It ticks the promise off when it sees the work done.",
        link_label: "How the list is built",
    },
];

pub struct DayEvent {
    pub id: &'static str,
    pub title: &'static str,
    /// Hours after 9:00, so 1.5 is 10:30.
    pub start: f64,
    pub hours: f64,
    pub time_label: &'static str,
}

pub const DAY_START_HOUR: u32 = 9;

pub const DAY_HOURS: u32 = 7;

pub static DAY_EVENTS: [DayEvent; 4] = [
    DayEvent {
        id: "standup",
        title: "Team standup",
        start: 0.0,
        hours: 0.5,
        time_label: "9:00",
    },
    DayEvent {
        id: "review",
        title: "Design review",
        start: 1.5,
        hours: 1.0,
        time_label: "10:30",
    },
    DayEvent {
        id: "lunch",
        title: "Lunch with Dieudonné",
        start: 3.5,
        hours: 1.0,
        time_label: "12:30",
    },
    DayEvent {
        id: "lisanga",
        title: "Call with Lisanga",
        start: 6.0,
        hours: 1.0,
        time_label: "15:00",
    },
];

pub const NEW_EVENT: DayEvent = DayEvent {
    id: "clinic",
    title: "Clinic visit",
    start: 1.5,
    hours: 1.0,
    time_label: "10:30",
};

pub const MOVED_REVIEW_START: f64 = 5.0;

pub struct PlanNotes {
    pub overlap: &'static str,
    pub moved: &'static str,
    pub calm: &'static str,
}

pub const PLAN_NOTES: PlanNotes = PlanNotes {
    overlap: "Clinic visit overlaps Design review",
    moved: "Moved Design review to 14:00, when everyone invited is free",
    calm: "Nothing overlaps today",
};

pub struct Incoming {
    pub from: &'static str,
    pub time: &'static str,
    pub text: &'static str,
}

pub const INCOMING: Incoming = Incoming {
    from: "Ines Okafor",
    time: "08:42",
    text: "Can you send the quote before Friday? We would like to sign next week.",
};

pub const DRAFT_REPLY: &str = "Hello Ines, thank you for waiting. The quote covers the three phases we discussed and the price holds until the 28th. If it works for you, I can send the contract on Monday morning. Naomi";

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Commitment {
    pub id: &'static str,
    pub text: &'static str,
    pub due: &'static str,
}

pub static COMMITMENTS: [Commitment; 3] = [
    Commitment {
        id: "quote",
        text: "Send the quote to Ines",
        due: "Fri",
    },
    Commitment {
        id: "contract",
        text: "Review the contract for Dieudonné",
        due: "Mon",
    },
    Commitment {
        id: "sister",
        text: "Call my sister",
        due: "Sun",
    },
];

pub const NEW_COMMITMENT: Commitment = Commitment {
    id: "report",
    text: "Ship the weekly report",
    due: "Wed",
};

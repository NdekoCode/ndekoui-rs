use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::words::words_of;

pub struct Desk {
    pub name: &'static str,
    pub desk: &'static str,
}

pub const BRAND: Desk = Desk {
    name: "Oatfield",
    desk: "Support",
};

pub const ME_NAME: &str = "Noor Haddad";

pub struct Agent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

pub const WRITER: Agent = Agent {
    name: "Writer",
    series: SeriesSlot::Three,
};

pub struct Model {
    pub name: &'static str,
    pub brand: BrandSlug,
}

pub const MODEL: Model = Model {
    name: "Claude Haiku",
    brand: BrandSlug::Claude,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TicketStatus {
    Open,
    Pending,
    Solved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority {
    High,
    Normal,
    Low,
}

#[derive(Debug, PartialEq)]
pub struct Customer {
    pub name: &'static str,
    pub email: &'static str,
    pub plan: &'static str,
    pub orders: &'static str,
    pub last_contact: &'static str,
}

#[derive(Debug, PartialEq)]
pub struct Ticket {
    pub id: &'static str,
    pub subject: &'static str,
    pub received_ago: &'static str,
    pub status: TicketStatus,
    pub priority: Priority,
    pub is_unread: bool,
    pub customer: Customer,
    pub message: &'static str,
    pub attachment: Option<&'static str>,
}

pub const SCRIPTED_TICKET: &str = "torn-bag";

/// Invented customers, orders and amounts. The figures are illustrative.
pub static TICKETS: [Ticket; 5] = [
    Ticket {
        id: SCRIPTED_TICKET,
        subject: "One bag arrived torn",
        received_ago: "12 min",
        status: TicketStatus::Open,
        priority: Priority::High,
        is_unread: true,
        customer: Customer {
            name: "Ines Marchetti",
            email: "ines@marchetti.example",
            plan: "Monthly, 2 bags",
            orders: "14 since March 2023",
            last_contact: "None before today",
        },
        message: "Hi, my order OF-20418 came today and one of the two bags is torn open, there is coffee all over the box. Can I get a refund for that bag?",
        attachment: Some("torn-bag.jpg"),
    },
    Ticket {
        id: "grind",
        subject: "Change my grind to espresso",
        received_ago: "38 min",
        status: TicketStatus::Open,
        priority: Priority::Normal,
        is_unread: true,
        customer: Customer {
            name: "Tomas Brandt",
            email: "tomas@brandt.example",
            plan: "Every two weeks, 1 bag",
            orders: "6 since January",
            last_contact: "3 weeks ago",
        },
        message: "I bought an espresso machine. Could my next bags be ground for espresso instead of filter?",
        attachment: None,
    },
    Ticket {
        id: "pause",
        subject: "Pause my plan for August",
        received_ago: "2 h",
        status: TicketStatus::Pending,
        priority: Priority::Low,
        is_unread: false,
        customer: Customer {
            name: "Aiko Tanaka",
            email: "aiko@tanaka.example",
            plan: "Monthly, 2 bags",
            orders: "9 since last June",
            last_contact: "Yesterday",
        },
        message: "I am away all of August. Can you pause my plan and start it again in September?",
        attachment: None,
    },
    Ticket {
        id: "address",
        subject: "New delivery address",
        received_ago: "3 h",
        status: TicketStatus::Open,
        priority: Priority::Normal,
        is_unread: false,
        customer: Customer {
            name: "Samuel Okoye",
            email: "samuel@okoye.example",
            plan: "Monthly, 1 bag",
            orders: "22 since 2022",
            last_contact: "5 months ago",
        },
        message: "We move on the 1st. Please send the next delivery to the new address, it is saved in my account.",
        attachment: None,
    },
    Ticket {
        id: "gift",
        subject: "Gift card not applied",
        received_ago: "Yesterday",
        status: TicketStatus::Solved,
        priority: Priority::Normal,
        is_unread: false,
        customer: Customer {
            name: "Clara Jensen",
            email: "clara@jensen.example",
            plan: "One order",
            orders: "1 this month",
            last_contact: "Yesterday",
        },
        message: "I entered my gift card at checkout and still paid the full price.",
        attachment: None,
    },
];

pub fn ticket_of(id: &str) -> &'static Ticket {
    let ticket = TICKETS.iter().find(|candidate| candidate.id == id);
    ticket.unwrap_or(&TICKETS[0])
}

/// The replies already sent on a ticket, by ticket.
pub const EARLIER_REPLIES: [(&str, &str); 1] = [(
    "gift",
    "Hi Clara, the card is now applied and the difference is back on your payment method. Noor, Oatfield support",
)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustomerKey {
    Plan,
    Orders,
    LastContact,
}

pub struct CustomerField {
    pub key: CustomerKey,
    pub label: &'static str,
}

pub static CUSTOMER_FIELDS: [CustomerField; 3] = [
    CustomerField {
        key: CustomerKey::Plan,
        label: "Plan",
    },
    CustomerField {
        key: CustomerKey::Orders,
        label: "Orders",
    },
    CustomerField {
        key: CustomerKey::LastContact,
        label: "Last contact",
    },
];

/// The value of the field `key` of `customer`.
pub fn customer_value_of(customer: &Customer, key: CustomerKey) -> &'static str {
    match key {
        CustomerKey::Plan => customer.plan,
        CustomerKey::Orders => customer.orders,
        CustomerKey::LastContact => customer.last_contact,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StepId {
    Read,
    Lookup,
    Search,
    Draft,
}

pub struct CopilotStep {
    pub id: StepId,
    pub title: &'static str,
    pub detail: &'static str,
    pub done_summary: &'static str,
}

static STEPS: [CopilotStep; 4] = [
    CopilotStep {
        id: StepId::Read,
        title: "Read the ticket",
        detail: "One message and one photo",
        done_summary: "A torn bag, asks for a refund",
    },
    CopilotStep {
        id: StepId::Lookup,
        title: "Look up the customer",
        detail: "Plan, orders and earlier tickets",
        done_summary: "On a monthly plan, never wrote before",
    },
    CopilotStep {
        id: StepId::Search,
        title: "Search the help center",
        detail: "damaged bag refund",
        done_summary: "2 articles apply",
    },
    CopilotStep {
        id: StepId::Draft,
        title: "Draft a reply",
        detail: "From the two articles",
        done_summary: "Ready in the reply box",
    },
];

pub fn step_of(id: StepId) -> &'static CopilotStep {
    let step = STEPS.iter().find(|candidate| candidate.id == id);
    step.unwrap_or(&STEPS[0])
}

#[derive(PartialEq)]
pub struct Article {
    pub number: u32,
    pub title: &'static str,
    pub excerpt: &'static str,
}

pub static ARTICLES: [Article; 2] = [
    Article {
        number: 1,
        title: "Damaged or missing items",
        excerpt: "A bag that arrives damaged is refunded in full.",
    },
    Article {
        number: 2,
        title: "When a refund reaches your card",
        excerpt: "Refunds reach the card in 3 to 5 working days.",
    },
];

pub struct Refund {
    pub amount: &'static str,
    pub card: &'static str,
    pub card_brand: BrandSlug,
    pub order: &'static str,
    pub reason: &'static str,
}

pub const REFUND: Refund = Refund {
    amount: "$19.00",
    card: "Visa ending 4417",
    card_brand: BrandSlug::Visa,
    order: "OF-20418",
    reason: "One of two bags arrived torn, with a photo",
};

/// True whether the refund is allowed or denied: the reply only says it was
/// asked for.
const DRAFT: &str = "Hi Ines, I am sorry one of your bags arrived torn. Damaged bags are refunded in full, [1] so I have asked for a refund of $19.00 on order OF-20418. You will get an email as soon as it is confirmed, and the money reaches your card within 3 to 5 working days. [2] Your next delivery is not affected. Noor, Oatfield support";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DraftToken {
    Word(String),
    Cite(u32),
}

/// The article number of a mark such as `[1]`, none for a word.
fn cited_of(piece: &str) -> Option<u32> {
    let opened = piece.strip_prefix('[')?;
    let digits = opened.strip_suffix(']')?;
    let is_number = !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit());
    if !is_number {
        return None;
    }
    digits.parse().ok()
}

fn token_of(piece: String) -> DraftToken {
    let Some(article) = cited_of(&piece) else {
        return DraftToken::Word(piece);
    };
    DraftToken::Cite(article)
}

pub fn draft_tokens() -> Vec<DraftToken> {
    let pieces = words_of(DRAFT);
    pieces.into_iter().map(token_of).collect()
}

fn is_word_piece(piece: &str) -> bool {
    cited_of(piece).is_none()
}

/// What Insert puts in the reply box: the draft without its marks.
pub fn draft_text() -> String {
    let pieces = words_of(DRAFT);
    let words: Vec<String> = pieces
        .into_iter()
        .filter(|piece| is_word_piece(piece))
        .collect();
    words.join(" ")
}

pub const EMPTY_SEND_HINT: &str = "Write a reply or insert the draft before you send";

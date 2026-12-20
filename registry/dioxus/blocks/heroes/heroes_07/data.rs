use crate::components::lib::brand_logos::BrandSlug;

#[derive(PartialEq)]
pub struct App {
    pub id: &'static str,
    pub name: &'static str,
    pub brand: BrandSlug,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RingId {
    Inner,
    Outer,
}

#[derive(PartialEq)]
pub struct Ring {
    pub id: RingId,
    pub apps: &'static [App],
    pub start_degrees: f64,
    pub turn_seconds: f64,
    pub is_reversed: bool,
}

pub struct Hero {
    pub eyebrow: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub box_label: &'static str,
    pub send_label: &'static str,
    pub sent_hint: &'static str,
    pub sent_announcement: &'static str,
}

pub const HERO: Hero = Hero {
    eyebrow: "An assistant for teams of two to twenty",
    title: "Ask one question and get the answer from every app you use",
    description: "Type it the way you would say it. The assistant reads your calendar, inbox, tracker and files, then answers with a link to where it found each part.",
    box_label: "Ask a question",
    send_label: "Ask",
    sent_hint: "Sign up to see the answer",
    sent_announcement: "Sign up to see the answer to your question",
};

pub const QUESTIONS: &[&str] = &[
    "Which invoices are still unpaid this month?",
    "What did I promise to send before Friday?",
    "Move my 3 pm with Amara to tomorrow morning",
    "Summarize the design review thread",
];

pub const INNER_RING: Ring = Ring {
    id: RingId::Inner,
    apps: &[
        App {
            id: "calendar",
            name: "Google Calendar",
            brand: BrandSlug::GoogleCalendar,
        },
        App {
            id: "gmail",
            name: "Gmail",
            brand: BrandSlug::Gmail,
        },
        App {
            id: "notion",
            name: "Notion",
            brand: BrandSlug::Notion,
        },
        App {
            id: "drive",
            name: "Google Drive",
            brand: BrandSlug::GoogleDrive,
        },
    ],
    start_degrees: 45.0,
    turn_seconds: 90.0,
    is_reversed: false,
};

pub const OUTER_RING: Ring = Ring {
    id: RingId::Outer,
    apps: &[
        App {
            id: "linear",
            name: "Linear",
            brand: BrandSlug::Linear,
        },
        App {
            id: "github",
            name: "GitHub",
            brand: BrandSlug::GitHub,
        },
        App {
            id: "figma",
            name: "Figma",
            brand: BrandSlug::Figma,
        },
        App {
            id: "stripe",
            name: "Stripe",
            brand: BrandSlug::Stripe,
        },
        App {
            id: "jira",
            name: "Jira",
            brand: BrandSlug::Jira,
        },
    ],
    start_degrees: -36.0,
    turn_seconds: 140.0,
    is_reversed: true,
};

/// Every app of both rings, the inner ones first.
pub fn apps() -> Vec<&'static App> {
    let inner = INNER_RING.apps.iter();
    let both = inner.chain(OUTER_RING.apps.iter());
    both.collect()
}

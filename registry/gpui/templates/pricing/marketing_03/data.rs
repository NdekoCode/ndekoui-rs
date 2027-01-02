use ndekoui_gpui::icons::{GithubIcon, Icon, LinkedinBrandIcon, YoutubeBrandIcon};

pub const PRICING_ANCHOR: &str = "pricing";

pub const FAQ_ANCHOR: &str = "faq";

#[derive(PartialEq, Clone)]
pub struct NavLink {
    pub id: &'static str,
    pub label: &'static str,
    pub href: &'static str,
}

pub const NAV_LINKS: &[NavLink] = &[
    NavLink {
        id: "features",
        label: "Features",
        href: "#",
    },
    NavLink {
        id: "pricing",
        label: "Pricing",
        href: "#pricing",
    },
    NavLink {
        id: "changelog",
        label: "Changelog",
        href: "#",
    },
    NavLink {
        id: "contact",
        label: "Contact",
        href: "#",
    },
];

pub const CURRENT_LINK_ID: Option<&str> = Some("pricing");

#[derive(Clone)]
pub struct Header {
    pub tagline: &'static str,
    pub action: &'static str,
    pub action_href: &'static str,
}

pub const HEADER: Header = Header {
    tagline: "Invoices that match the hours your studio worked",
    action: "Start a free month",
    action_href: "#",
};

#[derive(Clone)]
pub struct Plan {
    pub name: &'static str,
    pub description: &'static str,
    pub price_per_seat: i32,
    pub min_seats: i32,
    pub max_seats: i32,
    pub default_seats: i32,
    pub action: &'static str,
    pub footnote: &'static str,
}

pub const PLAN: Plan = Plan {
    name: "Studio plan",
    description: "One plan with every feature. You pay for each person who sends invoices.",
    price_per_seat: 18,
    min_seats: 1,
    max_seats: 50,
    default_seats: 3,
    action: "Start a free month",
    footnote: "Example prices in US dollars, taxes added at checkout",
};

#[derive(Clone)]
pub struct Section {
    pub title: &'static str,
    pub description: &'static str,
}

pub const PRICING: Section = Section {
    title: "One price per person who sends invoices, every feature included",
    description: "No feature is held back for a bigger tier. Add a seat when someone new starts sending invoices, remove it when they stop.",
};

#[derive(Clone)]
pub struct FeatureRow {
    pub feature: &'static str,
    pub value: &'static str,
}

pub struct FeatureGroup {
    pub title: &'static str,
    pub rows: &'static [FeatureRow],
}

pub const FEATURE_GROUPS: &[FeatureGroup] = &[
    FeatureGroup {
        title: "Invoicing",
        rows: &[
            FeatureRow {
                feature: "Invoices per month",
                value: "Unlimited",
            },
            FeatureRow {
                feature: "Recurring invoices",
                value: "Included",
            },
            FeatureRow {
                feature: "Currencies",
                value: "Any your client pays in",
            },
        ],
    },
    FeatureGroup {
        title: "Time",
        rows: &[
            FeatureRow {
                feature: "Timers and timesheets",
                value: "Included",
            },
            FeatureRow {
                feature: "Rates per person or per task",
                value: "Included",
            },
        ],
    },
    FeatureGroup {
        title: "Getting paid",
        rows: &[
            FeatureRow {
                feature: "Payment links by card or transfer",
                value: "Included",
            },
            FeatureRow {
                feature: "Automatic reminders",
                value: "Up to three per invoice",
            },
        ],
    },
    FeatureGroup {
        title: "Workspace",
        rows: &[
            FeatureRow {
                feature: "Clients",
                value: "Unlimited",
            },
            FeatureRow {
                feature: "Exports",
                value: "CSV and PDF",
            },
            FeatureRow {
                feature: "Support",
                value: "Email, answered by a person",
            },
        ],
    },
];

#[derive(Clone)]
pub struct Question {
    pub id: &'static str,
    pub question: &'static str,
    pub answer: &'static str,
}

pub const FAQ: Section = Section {
    title: "Questions about the Studio plan",
    description: "What studios ask before picking a number of seats",
};

pub const QUESTIONS: &[Question] = &[
    Question {
        id: "seat",
        question: "Who needs a seat?",
        answer: "Each person who sends invoices. Add a seat when someone new starts sending invoices, and remove it when they stop.",
    },
    Question {
        id: "reminders",
        question: "How many reminders go out for a late invoice?",
        answer: "Up to three per invoice, in the tone and rhythm you choose. They stop the moment a payment arrives.",
    },
    Question {
        id: "trial",
        question: "Do I need a card for the free month?",
        answer: "No. The first month starts without a card, and you can cancel from the billing page at any time.",
    },
    Question {
        id: "currency",
        question: "Can clients pay in their own currency?",
        answer: "Yes. Each invoice goes out in the currency your client pays in, with a link to pay by card or bank transfer.",
    },
    Question {
        id: "taxes",
        question: "Are taxes part of the price per seat?",
        answer: "No. Taxes are added at checkout, on top of the price per seat.",
    },
];

#[derive(Clone)]
pub struct Person {
    pub name: &'static str,
}

pub struct Contact {
    pub person: Person,
    pub lead: &'static str,
    pub link_label: &'static str,
    pub href: &'static str,
    pub tail: &'static str,
}

pub const CONTACT: Contact = Contact {
    person: Person { name: "Dev Raman" },
    lead: "Still wondering about something?",
    link_label: "Write to billing@tallyfold.example",
    href: "mailto:billing@tallyfold.example",
    tail: "and a person from the team answers.",
};

#[derive(Clone)]
pub struct FooterLink {
    pub label: &'static str,
    pub href: &'static str,
    pub is_current: bool,
}

pub struct SocialLink {
    pub label: &'static str,
    pub href: &'static str,
    pub icon: Icon,
}

#[derive(Clone)]
pub struct Brand {
    pub name: &'static str,
    pub copyright: &'static str,
}

pub const BRAND: Brand = Brand {
    name: "Tallyfold",
    copyright: "© 2026 Tallyfold",
};

pub const FOOTER_LINKS: &[FooterLink] = &[
    FooterLink {
        label: "Pricing",
        href: "#pricing",
        is_current: true,
    },
    FooterLink {
        label: "Changelog",
        href: "#",
        is_current: false,
    },
    FooterLink {
        label: "Status",
        href: "#",
        is_current: false,
    },
    FooterLink {
        label: "Privacy",
        href: "#",
        is_current: false,
    },
    FooterLink {
        label: "Terms",
        href: "#",
        is_current: false,
    },
    FooterLink {
        label: "Contact",
        href: "#",
        is_current: false,
    },
];

pub const SOCIAL_LINKS: &[SocialLink] = &[
    SocialLink {
        label: "Tallyfold on GitHub",
        href: "#",
        icon: GithubIcon,
    },
    SocialLink {
        label: "Tallyfold on LinkedIn",
        href: "#",
        icon: LinkedinBrandIcon,
    },
    SocialLink {
        label: "Tallyfold on YouTube",
        href: "#",
        icon: YoutubeBrandIcon,
    },
];

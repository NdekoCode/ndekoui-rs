use ndekoui_gpui::icons::{ClockIcon, GlobeIcon, Icon, LinkedinBrandIcon, MailIcon, TwitterXIcon};

pub const CONTACT_ANCHOR: &str = "contact";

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
        href: "#",
    },
    NavLink {
        id: "docs",
        label: "Docs",
        href: "#",
    },
    NavLink {
        id: "contact",
        label: "Contact",
        href: "#contact",
    },
];

pub const CURRENT_LINK_ID: &str = "contact";

#[derive(Clone)]
pub struct Header {
    pub tagline: &'static str,
    pub action: &'static str,
    pub action_href: &'static str,
}

pub const HEADER: Header = Header {
    tagline: "A shared inbox that stays calm on a busy Monday",
    action: "Ask for a trial",
    action_href: "#contact",
};

pub struct ContactDetail {
    pub icon: Icon,
    pub label: &'static str,
    pub value: &'static str,
    pub href: Option<&'static str>,
}

#[derive(Clone)]
pub struct Intro {
    pub title: &'static str,
    pub description: &'static str,
}

pub const CONTACT: Intro = Intro {
    title: "Talk to the people who build Driftdesk",
    description: "Tell us how your team answers customers today. We reply with a setup that fits, and a trial workspace if you want one.",
};

pub const CONTACT_DETAILS: &[ContactDetail] = &[
    ContactDetail {
        icon: MailIcon,
        label: "Email",
        value: "sales@driftdesk.example",
        href: Some("mailto:sales@driftdesk.example"),
    },
    ContactDetail {
        icon: ClockIcon,
        label: "Reply time",
        value: "Within one working day, Monday to Friday",
        href: None,
    },
    ContactDetail {
        icon: GlobeIcon,
        label: "Team",
        value: "Kinshasa, Lisbon and Nairobi",
        href: None,
    },
];

#[derive(Clone)]
pub struct TeamSize {
    pub value: &'static str,
    pub label: &'static str,
}

pub const TEAM_SIZES: &[TeamSize] = &[
    TeamSize {
        value: "1-10",
        label: "1 to 10 people",
    },
    TeamSize {
        value: "11-50",
        label: "11 to 50 people",
    },
    TeamSize {
        value: "51-200",
        label: "51 to 200 people",
    },
    TeamSize {
        value: "201+",
        label: "More than 200 people",
    },
];

#[derive(Clone)]
pub struct Question {
    pub id: &'static str,
    pub question: &'static str,
    pub answer: &'static str,
}

pub struct QuestionGroup {
    pub id: &'static str,
    pub title: &'static str,
    pub questions: &'static [Question],
}

#[derive(Clone)]
pub struct FaqIntro {
    pub title: &'static str,
    pub description: &'static str,
    pub contact_label: &'static str,
    pub contact_href: &'static str,
}

pub const FAQ: FaqIntro = FaqIntro {
    title: "Questions teams ask before switching",
    description: "Short answers about moving to Driftdesk. If yours is missing, the support team answers it by email.",
    contact_label: "Write to support",
    contact_href: "mailto:support@driftdesk.example",
};

pub const QUESTION_GROUPS: &[QuestionGroup] = &[
    QuestionGroup {
        id: "marketing-05-getting-started",
        title: "Getting started",
        questions: &[
            Question {
                id: "import",
                question: "Can we bring our old conversations with us?",
                answer: "Yes. Connect your current inbox and Driftdesk imports the last twelve months of conversations, with their tags and their authors.",
            },
            Question {
                id: "setup",
                question: "How long does the setup take?",
                answer: "Forwarding your support address and inviting the team is enough to start. Routing rules and saved replies can come later.",
            },
            Question {
                id: "channels",
                question: "Which channels can we answer from Driftdesk?",
                answer: "Email, the chat widget on your site and contact forms. Each conversation keeps its channel, so replies leave the way the message came in.",
            },
        ],
    },
    QuestionGroup {
        id: "marketing-05-billing",
        title: "Billing",
        questions: &[
            Question {
                id: "seats",
                question: "Do we pay for people who only read?",
                answer: "No. A seat is someone who replies to customers. Teammates who read conversations and leave private notes are free.",
            },
            Question {
                id: "cancel",
                question: "What happens to our data if we cancel?",
                answer: "You can export every conversation as CSV or JSON for thirty days after cancelling. After that the workspace is deleted.",
            },
        ],
    },
    QuestionGroup {
        id: "marketing-05-security",
        title: "Data and security",
        questions: &[
            Question {
                id: "storage",
                question: "Where are conversations stored?",
                answer: "In the region you pick when you create the workspace. Attachments stay in the same region as the messages they belong to.",
            },
            Question {
                id: "access",
                question: "Can we limit who sees which inbox?",
                answer: "Yes. Each inbox has its own members, and an admin can hide an inbox from everyone who is not on it.",
            },
        ],
    },
];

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
    name: "Driftdesk",
    copyright: "© 2026 Driftdesk",
};

pub const FOOTER_LINKS: &[FooterLink] = &[
    FooterLink {
        label: "Features",
        href: "#",
        is_current: false,
    },
    FooterLink {
        label: "Pricing",
        href: "#",
        is_current: false,
    },
    FooterLink {
        label: "Docs",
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
        href: "#contact",
        is_current: true,
    },
];

pub const SOCIAL_LINKS: &[SocialLink] = &[
    SocialLink {
        label: "Driftdesk on LinkedIn",
        href: "#",
        icon: LinkedinBrandIcon,
    },
    SocialLink {
        label: "Driftdesk on X",
        href: "#",
        icon: TwitterXIcon,
    },
];

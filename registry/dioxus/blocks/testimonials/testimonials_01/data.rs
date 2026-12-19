use crate::components::lib::brand_logos::BrandSlug;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeId {
    Replies,
    Handoffs,
    Setup,
}

/// A theme the quotes are narrowed to, or all of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeChoice {
    All,
    Theme(ThemeId),
}

/// The id a choice goes by in the toggle group.
pub fn choice_key_of(choice: ThemeChoice) -> &'static str {
    match choice {
        ThemeChoice::All => "all",
        ThemeChoice::Theme(ThemeId::Replies) => "replies",
        ThemeChoice::Theme(ThemeId::Handoffs) => "handoffs",
        ThemeChoice::Theme(ThemeId::Setup) => "setup",
    }
}

pub struct Theme {
    pub id: ThemeId,
    pub label: &'static str,
    pub spoken: &'static str,
}

/// A quote is written in parts: the phrase is the one its theme lights, a brand part wears its real mark.
pub enum QuotePart {
    Text(&'static str),
    Phrase(&'static str),
    Brand {
        brand: BrandSlug,
        text: &'static str,
    },
}

pub struct Person {
    pub name: &'static str,
    pub role: &'static str,
    pub company: &'static str,
}

pub struct Quote {
    pub id: &'static str,
    pub theme: ThemeId,
    pub parts: &'static [QuotePart],
    pub person: Person,
}

pub struct Section {
    pub label: &'static str,
    pub title: &'static str,
    pub lead: &'static str,
}

pub const SECTION: Section = Section {
    label: "Customer quotes",
    title: "What support teams say after a month on Tidewell",
    lead: "Leads and agents on replies that arrive drafted, on fewer handoffs and on a setup that took an afternoon.",
};

pub const THEMES: &[Theme] = &[
    Theme {
        id: ThemeId::Replies,
        label: "Faster replies",
        spoken: "faster replies",
    },
    Theme {
        id: ThemeId::Handoffs,
        label: "Fewer handoffs",
        spoken: "fewer handoffs",
    },
    Theme {
        id: ThemeId::Setup,
        label: "Quick setup",
        spoken: "a quick setup",
    },
];

/// Invented people and companies. The quotes are samples written for this block.
pub const QUOTES: &[Quote] = &[
    Quote {
        id: "mara",
        theme: ThemeId::Replies,
        parts: &[
            QuotePart::Text(
                "By the time I open a ticket the reply is already written, with the order pulled from ",
            ),
            QuotePart::Brand {
                brand: BrandSlug::Shopify,
                text: "Shopify",
            },
            QuotePart::Text(". Most mornings I read it, change a line and send. "),
            QuotePart::Phrase("Our first reply went from hours to minutes"),
            QuotePart::Text(" without anyone working faster."),
        ],
        person: Person {
            name: "Mara Lindqvist",
            role: "Head of Support",
            company: "Northfold Outdoor",
        },
    },
    Quote {
        id: "tomas",
        theme: ThemeId::Handoffs,
        parts: &[
            QuotePart::Text(
                "Refunds used to bounce between three of us. Now the draft already holds the charge from ",
            ),
            QuotePart::Brand {
                brand: BrandSlug::Stripe,
                text: "Stripe",
            },
            QuotePart::Text(" and the policy line, so "),
            QuotePart::Phrase("one person closes it"),
            QuotePart::Text(" from start to finish."),
        ],
        person: Person {
            name: "Tomás Ferreira",
            role: "Support engineer",
            company: "Parcelwise",
        },
    },
    Quote {
        id: "aiko",
        theme: ThemeId::Setup,
        parts: &[
            QuotePart::Phrase("We were answering with it the same afternoon."),
            QuotePart::Text(" It read our help pages in "),
            QuotePart::Brand {
                brand: BrandSlug::Notion,
                text: "Notion",
            },
            QuotePart::Text(" and asked about the two policies it could not find."),
        ],
        person: Person {
            name: "Aiko Tanabe",
            role: "Operations lead",
            company: "Kettle & Crumb",
        },
    },
    Quote {
        id: "daniel",
        theme: ThemeId::Replies,
        parts: &[
            QuotePart::Text("Patients write to us at night. "),
            QuotePart::Phrase("The drafts are waiting when we come in"),
            QuotePart::Text(", sorted by what is urgent."),
        ],
        person: Person {
            name: "Daniel Osei",
            role: "Support lead",
            company: "Lumen Dental Group",
        },
    },
    Quote {
        id: "priya",
        theme: ThemeId::Handoffs,
        parts: &[
            QuotePart::Text(
                "Warranty claims come in tagged, with the photos attached and the frame number read off them, so ",
            ),
            QuotePart::Phrase("nothing waits a day in the wrong queue"),
            QuotePart::Text(" any more."),
        ],
        person: Person {
            name: "Priya Raman",
            role: "Customer care manager",
            company: "Orbitwheel Bikes",
        },
    },
    Quote {
        id: "jonas",
        theme: ThemeId::Replies,
        parts: &[
            QuotePart::Text("I am the support team. "),
            QuotePart::Phrase("A forty minute inbox now takes me ten"),
            QuotePart::Text(", and I still sign every reply myself."),
        ],
        person: Person {
            name: "Jonas Weber",
            role: "Founder",
            company: "Fernhill Studio",
        },
    },
    Quote {
        id: "sofia",
        theme: ThemeId::Handoffs,
        parts: &[
            QuotePart::Text("Bugs go straight to "),
            QuotePart::Brand {
                brand: BrandSlug::Linear,
                text: "Linear",
            },
            QuotePart::Text(" with the steps the customer took written out. "),
            QuotePart::Phrase("Engineering stopped asking us for details"),
            QuotePart::Text(" the week we switched."),
        ],
        person: Person {
            name: "Sofia Marchetti",
            role: "Head of Customer Experience",
            company: "Brightmoor Insurance",
        },
    },
    Quote {
        id: "kwame",
        theme: ThemeId::Setup,
        parts: &[
            QuotePart::Text("There was no training week. "),
            QuotePart::Phrase("I learned it by sending my first ten replies"),
            QuotePart::Text(", and the drafts got closer to how I write by the end of the day."),
        ],
        person: Person {
            name: "Kwame Asante",
            role: "Support agent",
            company: "Saltmarsh Coffee",
        },
    },
    Quote {
        id: "elif",
        theme: ThemeId::Replies,
        parts: &[
            QuotePart::Text("On Mondays "),
            QuotePart::Phrase("the weekend backlog is gone before lunch"),
            QuotePart::Text(
                ", and the tone still sounds like us because it learned from our old replies.",
            ),
        ],
        person: Person {
            name: "Elif Kaya",
            role: "Team lead",
            company: "Quillstack",
        },
    },
];

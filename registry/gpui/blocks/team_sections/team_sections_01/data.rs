#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SocialKind {
    Linkedin,
    X,
    Github,
}

#[derive(PartialEq, Eq, Clone)]
pub struct Social {
    pub kind: SocialKind,
    pub href: &'static str,
}

#[derive(PartialEq, Eq)]
pub struct Member {
    pub id: &'static str,
    pub name: &'static str,
    pub role: &'static str,
    pub location: &'static str,
    pub bio: &'static str,
    pub socials: &'static [Social],
}

#[derive(Clone)]
pub struct Section {
    pub label: &'static str,
    pub title: &'static str,
    pub lead: &'static str,
}

#[derive(Clone)]
pub struct Opening {
    pub title: &'static str,
    pub text: &'static str,
    pub link_label: &'static str,
    pub href: &'static str,
}

pub const SECTION: Section = Section {
    label: "Team",
    title: "The people behind Ledgerline",
    lead: "Accountants, engineers and designers in seven cities. Everyone answers support one morning a week.",
};

pub const OPENING: Opening = Opening {
    title: "Your name here",
    text: "We are hiring a support engineer, in Lisbon or remote.",
    link_label: "See open roles",
    href: "#",
};

pub const MEMBERS: &[Member] = &[
    Member {
        id: "clara",
        name: "Clara Nyström",
        role: "Co-founder and CEO",
        location: "Stockholm",
        bio: "Clara spent eight years closing the books at a shipping company before she started Ledgerline. She still reconciles one real account by hand every month to see where the product gets it wrong, and she reads every support message with the word refund in it. Outside work she rows on Lake Mälaren.",
        socials: &[
            Social {
                kind: SocialKind::Linkedin,
                href: "#",
            },
            Social {
                kind: SocialKind::X,
                href: "#",
            },
        ],
    },
    Member {
        id: "kofi",
        name: "Kofi Mensah",
        role: "Co-founder and CTO",
        location: "Accra",
        bio: "Kofi built payment systems for mobile money before Ledgerline, which is why every amount in the product is stored in minor units and every rounding rule has a test with a name. He leads engineering, reviews the migrations himself and keeps a list of the bugs that taught him something.",
        socials: &[
            Social {
                kind: SocialKind::Linkedin,
                href: "#",
            },
            Social {
                kind: SocialKind::Github,
                href: "#",
            },
            Social {
                kind: SocialKind::X,
                href: "#",
            },
        ],
    },
    Member {
        id: "lea",
        name: "Lea Fischer",
        role: "Design lead",
        location: "Berlin",
        bio: "Lea designs the reconciliation screens, the part of the product people look at for hours at month end. She tests every change with three accountants before it ships and keeps a folder of the spreadsheets customers sent her, which she calls the real design system.",
        socials: &[Social {
            kind: SocialKind::Linkedin,
            href: "#",
        }],
    },
    Member {
        id: "arjun",
        name: "Arjun Mehta",
        role: "Machine learning engineer",
        location: "Bengaluru",
        bio: "Arjun trains the models that match bank lines to invoices. He measures them on the books of customers who agreed to share them, never on made-up data, and writes the release note of every model change in plain words an accountant can check.",
        socials: &[
            Social {
                kind: SocialKind::Github,
                href: "#",
            },
            Social {
                kind: SocialKind::Linkedin,
                href: "#",
            },
        ],
    },
    Member {
        id: "sofia",
        name: "Sofía Paredes",
        role: "Head of Customer Success",
        location: "Mexico City",
        bio: "Sofía moves every new customer from spreadsheets to Ledgerline, usually within a week. She has moved the books of a ferry company, two breweries and a chain of dental clinics, and turns the questions people ask during that week into the guides of the help center.",
        socials: &[
            Social {
                kind: SocialKind::Linkedin,
                href: "#",
            },
            Social {
                kind: SocialKind::X,
                href: "#",
            },
        ],
    },
    Member {
        id: "patrick",
        name: "Patrick Ilunga",
        role: "Infrastructure engineer",
        location: "Kinshasa",
        bio: "Patrick keeps Ledgerline running at month end, when traffic triples in two days. He wrote the runbooks the whole team follows during an incident, and he is the reason every backup is restored once a week on a machine nobody uses, just to prove that it works.",
        socials: &[Social {
            kind: SocialKind::Github,
            href: "#",
        }],
    },
    Member {
        id: "mei",
        name: "Mei Lin",
        role: "Accountant in residence",
        location: "Singapore",
        bio: "Mei is a chartered accountant who works inside the product team. She checks every rule the product learns against how accountants really close a month, writes the test cases for the tax rules of eleven countries and says no more often than anyone else here.",
        socials: &[Social {
            kind: SocialKind::Linkedin,
            href: "#",
        }],
    },
];

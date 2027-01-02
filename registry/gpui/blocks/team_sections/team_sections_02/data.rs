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

#[derive(PartialEq, Eq)]
pub struct Group {
    pub id: &'static str,
    pub name: &'static str,
    pub members: &'static [Member],
}

#[derive(Clone)]
pub struct Section {
    pub label: &'static str,
    pub title: &'static str,
    pub lead: &'static str,
}

pub const SECTION: Section = Section {
    label: "Team",
    title: "Who builds Fieldnote",
    lead: "Seven people across three teams. Open a name to read what they work on and how to reach them.",
};

pub const GROUPS: &[Group] = &[
    Group {
        id: "product",
        name: "Product",
        members: &[
            Member {
                id: "hanna",
                name: "Hanna Virtanen",
                role: "Co-founder, product",
                location: "Helsinki",
                bio: "Hanna ran research interviews for six years and lost count of the notes she never read again. She decides what Fieldnote writes down and, just as often, what it leaves out.",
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
                id: "diego",
                name: "Diego Álvarez",
                role: "Product designer",
                location: "Valencia",
                bio: "Diego designs the summary page people open after every call. He reads a hundred real summaries a week, with permission, and redraws the page whenever people skip the same part of it.",
                socials: &[Social {
                    kind: SocialKind::Linkedin,
                    href: "#",
                }],
            },
        ],
    },
    Group {
        id: "engineering",
        name: "Engineering",
        members: &[
            Member {
                id: "ayesha",
                name: "Ayesha Siddiqui",
                role: "Co-founder, engineering",
                location: "Toronto",
                bio: "Ayesha built the pipeline that turns a call into a transcript and a transcript into decisions. She is the reason a recording is deleted the moment its summary is approved.",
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
                id: "ben",
                name: "Ben Kalala",
                role: "Speech recognition engineer",
                location: "Kinshasa",
                bio: "Ben tunes how Fieldnote hears accents, crosstalk and bad microphones, in French and Lingala as much as in English. He keeps a library of the hardest calls customers agreed to share and replays all of them before every release.",
                socials: &[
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
                id: "yuki",
                name: "Yuki Sato",
                role: "Frontend engineer",
                location: "Osaka",
                bio: "Yuki builds the editor where people fix a summary before it is shared. Every shortcut in it exists because someone asked for it twice in support.",
                socials: &[Social {
                    kind: SocialKind::Github,
                    href: "#",
                }],
            },
        ],
    },
    Group {
        id: "customers",
        name: "Customers",
        members: &[
            Member {
                id: "rosa",
                name: "Rosa Delgado",
                role: "Customer support lead",
                location: "Buenos Aires",
                bio: "Rosa answers support in Spanish, Portuguese and English, and writes down every question that took more than one reply. Those questions become the next week’s fixes.",
                socials: &[Social {
                    kind: SocialKind::Linkedin,
                    href: "#",
                }],
            },
            Member {
                id: "liam",
                name: "Liam O’Connor",
                role: "Solutions engineer",
                location: "Dublin",
                bio: "Liam helps larger teams connect Fieldnote to their calendars and their wikis. He has sat in on more onboarding calls than anyone here and still takes his own notes by hand.",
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
        ],
    },
];

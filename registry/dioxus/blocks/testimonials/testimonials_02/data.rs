use crate::components::lib::brand_logos::BrandSlug;

pub enum QuotePart {
    Text(&'static str),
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

pub struct Slide {
    pub id: &'static str,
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
    title: "Teams that stopped taking meeting notes",
    lead: "Fieldnote writes the summary while you talk and files each follow-up where it belongs.",
};

/// Invented people and companies. The quotes are samples written for this block.
pub const SLIDES: &[Slide] = &[
    Slide {
        id: "ines",
        parts: &[
            QuotePart::Text("I stopped typing during client calls. Fieldnote joins from "),
            QuotePart::Brand {
                brand: BrandSlug::GoogleCalendar,
                text: "Google Calendar",
            },
            QuotePart::Text(", writes the summary while we talk and has the follow-ups in "),
            QuotePart::Brand {
                brand: BrandSlug::HubSpot,
                text: "HubSpot",
            },
            QuotePart::Text(" before I close the tab."),
        ],
        person: Person {
            name: "Ines Carvalho",
            role: "Account director",
            company: "Harbourline Logistics",
        },
    },
    Slide {
        id: "rafael",
        parts: &[
            QuotePart::Text("Our standups used to repeat themselves. Now the notes land in "),
            QuotePart::Brand {
                brand: BrandSlug::Linear,
                text: "Linear",
            },
            QuotePart::Text(
                " as issues with an owner, and the next standup starts from what moved.",
            ),
        ],
        person: Person {
            name: "Rafael Moreno",
            role: "Engineering manager",
            company: "Mossgrove Labs",
        },
    },
    Slide {
        id: "hannah",
        parts: &[QuotePart::Text(
            "The summaries read as if a colleague wrote them: short, in our words, and they never record a decision we did not make.",
        )],
        person: Person {
            name: "Hannah Kowalczyk",
            role: "Chief of staff",
            company: "Ostrava Labs",
        },
    },
    Slide {
        id: "amara",
        parts: &[QuotePart::Text(
            "We run interviews in five languages. Every transcript comes back in English with the quotes kept in the original, which is exactly what our researchers asked for.",
        )],
        person: Person {
            name: "Amara Nwosu",
            role: "Research lead",
            company: "Tallgrass Health",
        },
    },
    Slide {
        id: "mateo",
        parts: &[
            QuotePart::Text("Every decision goes into "),
            QuotePart::Brand {
                brand: BrandSlug::Notion,
                text: "Notion",
            },
            QuotePart::Text(
                " under the project it belongs to. Six months in, our wiki finally knows why things are the way they are.",
            ),
        ],
        person: Person {
            name: "Mateo Silva",
            role: "Product lead",
            company: "Windrose Travel",
        },
    },
];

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

pub struct Story {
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
    label: "Customer stories",
    title: "Shops that stopped reordering by feel",
    lead: "Stowly reads what sold and what is on the way, and tells you what will run out before it does.",
};

/// Invented people and companies. The quotes are samples written for this block.
pub const STORIES: &[Story] = &[
    Story {
        id: "grace",
        parts: &[QuotePart::Text(
            "We used to reorder on Sunday nights, by feel. Now Stowly tells us on Thursday what will run out next week, and it has been right often enough that we stopped checking twice.",
        )],
        person: Person {
            name: "Grace Mwangi",
            role: "Operations lead",
            company: "Pallet & Pine",
        },
    },
    Story {
        id: "lukas",
        parts: &[
            QuotePart::Text("It reads our sales from "),
            QuotePart::Brand {
                brand: BrandSlug::Shopify,
                text: "Shopify",
            },
            QuotePart::Text(
                " and the lead times of every supplier in one place. The reorder list is ready before I open the shop.",
            ),
        ],
        person: Person {
            name: "Lukas Brenner",
            role: "Founder",
            company: "Brenner Bikes",
        },
    },
    Story {
        id: "nadia",
        parts: &[QuotePart::Text(
            "The forecast explains itself. When it asks for twice the usual olive oil, it shows me the festival weekend it found in last year’s sales.",
        )],
        person: Person {
            name: "Nadia Haddad",
            role: "Buyer",
            company: "Cedar & Salt",
        },
    },
    Story {
        id: "owen",
        parts: &[
            QuotePart::Text("Purchase orders go straight to "),
            QuotePart::Brand {
                brand: BrandSlug::QuickBooks,
                text: "QuickBooks",
            },
            QuotePart::Text(
                ", so closing the month is one check instead of an afternoon of matching receipts.",
            ),
        ],
        person: Person {
            name: "Owen Prescott",
            role: "Finance manager",
            company: "Northline Pharmacy",
        },
    },
];

use ndekoui_gpui::icons::{GlobeIcon, HeadphonesIcon, Icon, ShieldCheckIcon, WalletIcon};

use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::brand_logos::BrandSlug;

pub const CARDS_ANCHOR: &str = "cards";

pub const FEED_ANCHOR: &str = "feed";

pub const PERKS_ANCHOR: &str = "perks";

pub const LAUNCH_ANCHOR: &str = "launch";

#[derive(PartialEq, Clone)]
pub struct NavLink {
    pub id: &'static str,
    pub label: &'static str,
    pub href: &'static str,
}

pub const NAV_LINKS: &[NavLink] = &[
    NavLink {
        id: "cards",
        label: "Cards",
        href: "#cards",
    },
    NavLink {
        id: "feed",
        label: "Live feed",
        href: "#feed",
    },
    NavLink {
        id: "perks",
        label: "Perks",
        href: "#perks",
    },
    NavLink {
        id: "launch",
        label: "Launch",
        href: "#launch",
    },
];

#[derive(Clone)]
pub struct Brand {
    pub name: &'static str,
    pub tagline: &'static str,
    pub copyright: &'static str,
}

pub const BRAND: Brand = Brand {
    name: "Tallypot",
    tagline: "A payment card a group shares",
    copyright: "© 2026 Tallypot",
};

#[derive(Clone)]
pub struct Header {
    pub action: &'static str,
    pub short_action: &'static str,
    pub action_href: &'static str,
}

pub const HEADER: Header = Header {
    action: "Reserve a card",
    short_action: "Reserve",
    action_href: "#launch",
};

#[derive(Clone)]
pub struct Hero {
    pub eyebrow: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub primary_action: &'static str,
    pub secondary_action: &'static str,
}

pub const HERO: Hero = Hero {
    eyebrow: "Launching soon",
    title: "One card for the whole group",
    description: "Tallypot is a payment card a group shares. Everyone pays with it, everyone sees who paid what, and the split is settled before the receipt is printed.",
    primary_action: "Reserve a card",
    secondary_action: "Watch a split happen",
};

pub struct GroupCard {
    pub id: &'static str,
    pub name: &'static str,
    pub series: SeriesSlot,
    pub network: BrandSlug,
    pub network_name: &'static str,
    pub last4: &'static str,
    pub members: &'static [&'static str],
    pub spent_cents: u32,
}

#[derive(Clone)]
pub struct CardsSection {
    pub note: &'static str,
    pub hint: &'static str,
}

pub const CARDS_SECTION: CardsSection = CardsSection {
    note: "Illustrative groups and balances",
    hint: "Drag the cards, use the arrow keys or pick a dot",
};

pub const START_INDEX: usize = 2;

pub const GROUP_CARDS: &[GroupCard] = &[
    GroupCard {
        id: "lisbon",
        name: "Lisbon trip",
        series: SeriesSlot::One,
        network: BrandSlug::Visa,
        network_name: "Visa",
        last4: "4821",
        members: &["Amani Kasongo", "Inès Duarte", "Kofi Asante", "Mira Holm"],
        spent_cents: 128450,
    },
    GroupCard {
        id: "flat",
        name: "Flat 4B",
        series: SeriesSlot::Two,
        network: BrandSlug::MasterCard,
        network_name: "Mastercard",
        last4: "9034",
        members: &["Esther Mbuyi", "Peter Otieno", "Marta Silva"],
        spent_cents: 64210,
    },
    GroupCard {
        id: "lunch",
        name: "Team lunches",
        series: SeriesSlot::Three,
        network: BrandSlug::Visa,
        network_name: "Visa",
        last4: "7716",
        members: &[
            "Samuel Mukendi",
            "Naomi Lutumba",
            "Daniel Okafor",
            "Camille Ndala",
            "Aline Kabongo",
        ],
        spent_cents: 31890,
    },
    GroupCard {
        id: "wedding",
        name: "Lubumbashi wedding",
        series: SeriesSlot::Four,
        network: BrandSlug::MasterCard,
        network_name: "Mastercard",
        last4: "2250",
        members: &[
            "Aline Kabongo",
            "Samuel Mukendi",
            "Esther Mbuyi",
            "Amani Kasongo",
        ],
        spent_cents: 482000,
    },
    GroupCard {
        id: "climbing",
        name: "Climbing club",
        series: SeriesSlot::Five,
        network: BrandSlug::Visa,
        network_name: "Visa",
        last4: "6602",
        members: &["Peter Otieno", "Mira Holm", "Kofi Asante"],
        spent_cents: 18775,
    },
];

#[derive(Clone)]
pub struct Goal {
    pub title: &'static str,
    pub description: &'static str,
    pub caption: &'static str,
    pub figure: f64,
    pub note: &'static str,
    pub replay: &'static str,
}

pub const GOAL: Goal = Goal {
    title: "A pot that reaches its goal",
    description: "Set a goal for the group and every payment moves the pot closer. When it is reached, everyone sees it at once.",
    caption: "Lubumbashi wedding fund, pooled by 4 people",
    figure: 4820.0,
    note: "Illustrative figure",
    replay: "Drop it again",
};

#[derive(Clone, PartialEq)]
pub struct FeedEvent {
    pub id: &'static str,
    pub payer: &'static str,
    pub place: &'static str,
    pub amount_cents: u32,
    pub ways: u32,
    pub owing: &'static [&'static str],
}

#[derive(Clone)]
pub struct FeedSection {
    pub title: &'static str,
    pub description: &'static str,
    pub total_label: &'static str,
    pub your_share_label: &'static str,
    pub note: &'static str,
}

pub const FEED_SECTION: FeedSection = FeedSection {
    title: "See who paid what as it happens",
    description: "Each payment shows up with its split. Open a row to see who owes their share.",
    total_label: "Spent this month",
    your_share_label: "Your share",
    note: "Illustrative group, names and amounts",
};

pub const FEED_START_CENTS: u32 = 128450;

pub const YOUR_SHARE: f64 = 0.25;

pub const FEED_EVENTS: &[FeedEvent] = &[
    FeedEvent {
        id: "market",
        payer: "Amani Kasongo",
        place: "Fish market, Marché Central",
        amount_cents: 4200,
        ways: 4,
        owing: &["Inès Duarte", "Kofi Asante", "Mira Holm"],
    },
    FeedEvent {
        id: "taxi",
        payer: "Inès Duarte",
        place: "Taxi to the airport",
        amount_cents: 1840,
        ways: 4,
        owing: &["Amani Kasongo", "Kofi Asante", "Mira Holm"],
    },
    FeedEvent {
        id: "dinner",
        payer: "Kofi Asante",
        place: "Dinner by the river",
        amount_cents: 9600,
        ways: 4,
        owing: &["Amani Kasongo", "Inès Duarte", "Mira Holm"],
    },
    FeedEvent {
        id: "coffee",
        payer: "Mira Holm",
        place: "Coffee, morning",
        amount_cents: 720,
        ways: 2,
        owing: &["Kofi Asante"],
    },
    FeedEvent {
        id: "apartment",
        payer: "Amani Kasongo",
        place: "Apartment, two nights",
        amount_cents: 21000,
        ways: 4,
        owing: &["Inès Duarte", "Kofi Asante", "Mira Holm"],
    },
    FeedEvent {
        id: "groceries",
        payer: "Inès Duarte",
        place: "Groceries",
        amount_cents: 3360,
        ways: 4,
        owing: &["Amani Kasongo", "Kofi Asante", "Mira Holm"],
    },
    FeedEvent {
        id: "metro",
        payer: "Kofi Asante",
        place: "Metro tickets",
        amount_cents: 1400,
        ways: 4,
        owing: &["Amani Kasongo", "Inès Duarte", "Mira Holm"],
    },
    FeedEvent {
        id: "boat",
        payer: "Mira Holm",
        place: "Boat tour",
        amount_cents: 6400,
        ways: 4,
        owing: &["Amani Kasongo", "Inès Duarte", "Kofi Asante"],
    },
];

pub const FEED_VISIBLE: usize = 4;

pub struct Perk {
    pub id: &'static str,
    pub icon: Icon,
    pub title: &'static str,
    pub description: &'static str,
    pub threshold: f64,
}

#[derive(Clone)]
pub struct PerksSection {
    pub title: &'static str,
    pub description: &'static str,
    pub spend_label: &'static str,
    pub note: &'static str,
}

pub const PERKS_SECTION: PerksSection = PerksSection {
    title: "Perks the group earns together",
    description: "Move the slider to the group spend of a month. Each perk fills as the group gets closer to it and ticks when it is reached.",
    spend_label: "Group spend in a month",
    note: "Illustrative perks and thresholds, in US dollars",
};

#[derive(Clone)]
pub struct SpendRange {
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

pub const SPEND_RANGE: SpendRange = SpendRange {
    min: 0.0,
    max: 2400.0,
    step: 50.0,
};

pub const DEFAULT_SPEND: f64 = 1900.0;

pub const PERKS: &[Perk] = &[
    Perk {
        id: "fx",
        icon: GlobeIcon,
        title: "No foreign fee",
        description: "Pay abroad at the rate of the day with nothing added",
        threshold: 300.0,
    },
    Perk {
        id: "cashback",
        icon: WalletIcon,
        title: "Group cashback",
        description: "A share of the monthly spend returns to the pot",
        threshold: 800.0,
    },
    Perk {
        id: "cover",
        icon: ShieldCheckIcon,
        title: "Trip cover",
        description: "Delays and lost bags are covered for the whole group",
        threshold: 1500.0,
    },
    Perk {
        id: "support",
        icon: HeadphonesIcon,
        title: "Priority support",
        description: "A person answers within the hour",
        threshold: 2200.0,
    },
];

#[derive(Clone)]
pub struct Launch {
    pub title: &'static str,
    pub description: &'static str,
    pub at: f64,
    pub units: [&'static str; 4],
    pub launched: &'static str,
    pub action: &'static str,
}

pub const LAUNCH: Launch = Launch {
    title: "Cards ship on 1 February 2027",
    description: "Reserve a card now and the first group on the list gets it first. Reserving costs nothing and can be cancelled.",
    at: 1_801_468_800_000.0,
    units: ["Days", "Hours", "Minutes", "Seconds"],
    launched: "Cards are shipping",
    action: "Reserve a card",
};

pub struct Share {
    pub title: &'static str,
    pub description: &'static str,
    pub link: &'static str,
    pub share_title: &'static str,
    pub share_text: &'static str,
    pub copy_label: &'static str,
    pub share_label: &'static str,
    pub members: &'static [&'static str],
    pub invited: &'static str,
    pub networks_title: &'static str,
}

pub const SHARE: Share = Share {
    title: "Invite the group before the card arrives",
    description: "Send the link to the people who will pay with the card. They join the group, and their share is ready on day one.",
    link: "tallypot.example/join/lisbon-4821",
    share_title: "Join our Tallypot group",
    share_text: "Join the Lisbon trip group on Tallypot",
    copy_label: "Copy link",
    share_label: "Share",
    members: &["Amani Kasongo", "Inès Duarte", "Kofi Asante"],
    invited: "Mira Holm",
    networks_title: "Pays where you already pay",
};

#[derive(Clone)]
pub struct NetworkMark {
    pub id: BrandSlug,
    pub name: &'static str,
}

pub const NETWORKS: &[NetworkMark] = &[
    NetworkMark {
        id: BrandSlug::ApplePay,
        name: "Apple Pay",
    },
    NetworkMark {
        id: BrandSlug::GooglePay,
        name: "Google Pay",
    },
    NetworkMark {
        id: BrandSlug::Visa,
        name: "Visa",
    },
    NetworkMark {
        id: BrandSlug::MasterCard,
        name: "Mastercard",
    },
];

#[derive(Clone)]
pub struct FooterLink {
    pub label: &'static str,
    pub href: &'static str,
}

pub const FOOTER_LINKS: &[FooterLink] = &[
    FooterLink {
        label: "Cards",
        href: "#cards",
    },
    FooterLink {
        label: "Privacy",
        href: "#",
    },
    FooterLink {
        label: "Terms",
        href: "#",
    },
    FooterLink {
        label: "Contact",
        href: "#",
    },
];

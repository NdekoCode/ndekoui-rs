use crate::components::lib::brand_logos::BrandSlug;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanId {
    Starter,
    Team,
    Business,
}

impl PlanId {
    /// The plan's name in radio values and data attributes.
    pub fn value(self) -> &'static str {
        match self {
            Self::Starter => "starter",
            Self::Team => "team",
            Self::Business => "business",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Plan {
    pub id: PlanId,
    pub name: &'static str,
    /// Dollars a month.
    pub price: u32,
    pub seats: u32,
    pub line: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeterId {
    Seats,
    Storage,
    Runs,
}

/// What each plan includes of one meter.
#[derive(Clone, Copy, PartialEq)]
pub struct Included {
    pub starter: f64,
    pub team: f64,
    pub business: f64,
}

impl Included {
    /// What `plan` includes.
    pub fn of(self, plan: PlanId) -> f64 {
        match plan {
            PlanId::Starter => self.starter,
            PlanId::Team => self.team,
            PlanId::Business => self.business,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Meter {
    pub id: MeterId,
    pub label: &'static str,
    pub used: f64,
    /// What the plan includes, so the meters follow a change of plan.
    pub included: Included,
    pub unit: &'static str,
    pub decimals: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardBrand {
    Visa,
    Mastercard,
    AmericanExpress,
}

impl CardBrand {
    /// The network's name, as a sentence says it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Visa => "Visa",
            Self::Mastercard => "Mastercard",
            Self::AmericanExpress => "American Express",
        }
    }

    /// The network's mark.
    pub fn slug(self) -> BrandSlug {
        match self {
            Self::Visa => BrandSlug::Visa,
            Self::Mastercard => BrandSlug::MasterCard,
            Self::AmericanExpress => BrandSlug::AmericanExpress,
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Card {
    pub brand: CardBrand,
    pub last4: String,
    pub expiry: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InvoiceStatus {
    Paid,
    Refunded,
}

impl InvoiceStatus {
    /// The status as the saved file writes it.
    pub fn value(self) -> &'static str {
        match self {
            Self::Paid => "paid",
            Self::Refunded => "refunded",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Invoice {
    pub id: &'static str,
    pub date: &'static str,
    /// Dollars.
    pub amount: f64,
    pub status: InvoiceStatus,
    pub lines: &'static [&'static str],
}

pub const WORKSPACE_NAME: &str = "Tidewell Studio";

pub const RENEWAL_DATE: &str = "30 Nov 2026";

pub const RENEWAL_DAY: &str = "30 Nov";

pub const USAGE_RESETS_ON: &str = "1 Dec";

/// From this share of what the plan includes, a meter turns to the warning pair.
pub const NEAR_LIMIT_SHARE: f64 = 0.8;

pub const PLANS: &[Plan] = &[
    Plan {
        id: PlanId::Starter,
        name: "Starter",
        price: 0,
        seats: 5,
        line: "For a small team trying things out",
    },
    Plan {
        id: PlanId::Team,
        name: "Team",
        price: 96,
        seats: 20,
        line: "Reports, automations and the desktop app",
    },
    Plan {
        id: PlanId::Business,
        name: "Business",
        price: 240,
        seats: 60,
        line: "Everything in Team, with sign-in rules and audit logs",
    },
];

pub const METERS: &[Meter] = &[
    Meter {
        id: MeterId::Seats,
        label: "Seats",
        used: 18.0,
        included: Included {
            starter: 5.0,
            team: 20.0,
            business: 60.0,
        },
        unit: "seats",
        decimals: 0,
    },
    Meter {
        id: MeterId::Storage,
        label: "File storage",
        used: 61.4,
        included: Included {
            starter: 10.0,
            team: 100.0,
            business: 500.0,
        },
        unit: "GB",
        decimals: 1,
    },
    Meter {
        id: MeterId::Runs,
        label: "Automation runs",
        used: 7860.0,
        included: Included {
            starter: 500.0,
            team: 10000.0,
            business: 50000.0,
        },
        unit: "runs",
        decimals: 0,
    },
];

/// The card on file when the page loads.
pub fn starting_card() -> Card {
    Card {
        brand: CardBrand::Visa,
        last4: "1881".to_string(),
        expiry: "08/28".to_string(),
    }
}

pub const INVOICES: &[Invoice] = &[
    Invoice {
        id: "TW-2611",
        date: "1 Nov 2026",
        amount: 96.0,
        status: InvoiceStatus::Paid,
        lines: &["Team plan, November 2026: $96.00"],
    },
    Invoice {
        id: "TW-2610",
        date: "1 Oct 2026",
        amount: 96.0,
        status: InvoiceStatus::Paid,
        lines: &["Team plan, October 2026: $96.00"],
    },
    Invoice {
        id: "TW-2609",
        date: "1 Sep 2026",
        amount: 105.6,
        status: InvoiceStatus::Paid,
        lines: &[
            "Team plan, September 2026: $96.00",
            "Automation runs over the plan: $9.60",
        ],
    },
    Invoice {
        id: "TW-2608",
        date: "1 Aug 2026",
        amount: 96.0,
        status: InvoiceStatus::Refunded,
        lines: &["Team plan, August 2026: $96.00", "Refunded on 4 Aug 2026"],
    },
];

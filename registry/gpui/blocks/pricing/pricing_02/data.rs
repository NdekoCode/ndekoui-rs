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

pub const SECTION: Section = Section {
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

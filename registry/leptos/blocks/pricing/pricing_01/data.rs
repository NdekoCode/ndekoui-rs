#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BillingPeriod {
    Monthly,
    Yearly,
}

pub struct Plan {
    #[allow(dead_code, reason = "React reads it, this flavour does not")]
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub monthly_price: i32,
    pub yearly_price: i32,
    pub features: &'static [&'static str],
    pub action: &'static str,
    pub is_featured: bool,
    pub tag: Option<&'static str>,
}

pub const DEFAULT_PERIOD: BillingPeriod = BillingPeriod::Monthly;

pub struct Section {
    pub title: &'static str,
    pub description: &'static str,
    pub yearly_note: &'static str,
    pub footnote: &'static str,
}

pub const SECTION: Section = Section {
    title: "Two plans, both with every editor feature",
    description: "Start alone and move to Studio when other people write with you. Your subscribers and archive come along.",
    yearly_note: "Two months free",
    footnote: "Example prices in US dollars, taxes added at checkout",
};

pub const PLANS: &[Plan] = &[
    Plan {
        id: "writer",
        name: "Writer",
        description: "For one person and one newsletter",
        monthly_price: 12,
        yearly_price: 120,
        features: &[
            "One newsletter",
            "Up to 2,000 subscribers",
            "Scheduled sends",
            "Your own domain",
        ],
        action: "Start with Writer",
        is_featured: false,
        tag: None,
    },
    Plan {
        id: "studio",
        name: "Studio",
        description: "For a small team with several publications",
        monthly_price: 30,
        yearly_price: 300,
        features: &[
            "Everything in Writer",
            "Up to five newsletters",
            "Up to 20,000 subscribers",
            "Three editor seats",
            "Paid subscriptions",
        ],
        action: "Start with Studio",
        is_featured: true,
        tag: Some("For teams"),
    },
];

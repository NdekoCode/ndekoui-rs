#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PlanId {
    Hobby,
    Growth,
    Scale,
}

#[derive(PartialEq)]
pub struct Plan {
    pub id: PlanId,
    pub name: &'static str,
    pub summary: &'static str,
    pub base_price: f64,
    pub included_requests: f64,
    /// For each thousand requests past the included ones.
    pub price_per_thousand: f64,
    pub action: &'static str,
}

pub const PLANS: &[Plan] = &[
    Plan {
        id: PlanId::Hobby,
        name: "Hobby",
        summary: "For a side project or a first prototype",
        base_price: 0.0,
        included_requests: 1_000.0,
        price_per_thousand: 4.0,
        action: "Start for free",
    },
    Plan {
        id: PlanId::Growth,
        name: "Growth",
        summary: "For an app with steady traffic",
        base_price: 29.0,
        included_requests: 25_000.0,
        price_per_thousand: 1.6,
        action: "Start with Growth",
    },
    Plan {
        id: PlanId::Scale,
        name: "Scale",
        summary: "For products that look up addresses all day",
        base_price: 249.0,
        included_requests: 250_000.0,
        price_per_thousand: 0.8,
        action: "Start with Scale",
    },
];

/// The volumes the track and the drag stop at, about evenly spaced on a log
/// scale.
pub const STOPS: &[f64] = &[
    500.0,
    600.0,
    800.0,
    1_000.0,
    1_200.0,
    1_500.0,
    2_000.0,
    2_500.0,
    3_000.0,
    4_000.0,
    5_000.0,
    6_000.0,
    8_000.0,
    10_000.0,
    12_000.0,
    15_000.0,
    20_000.0,
    25_000.0,
    30_000.0,
    40_000.0,
    50_000.0,
    60_000.0,
    80_000.0,
    100_000.0,
    120_000.0,
    150_000.0,
    200_000.0,
    250_000.0,
    300_000.0,
    400_000.0,
    500_000.0,
    600_000.0,
    800_000.0,
    1_000_000.0,
];

pub const MAX_VOLUME: f64 = 1_000_000.0;

pub const START_VOLUME: f64 = 12_000.0;

pub struct Section {
    pub title: &'static str,
    pub description: &'static str,
    pub over: &'static str,
    pub footnote: &'static str,
}

pub const SECTION: Section = Section {
    title: "Pricing that follows your requests",
    description: "Waypost turns addresses into points on a map. Type or drag the volume you expect and every plan below is priced for it.",
    over: "Prices here go up to 1,000,000 requests a month. Above that, we set a price with you.",
    footnote: "Illustrative prices in US dollars for an example API, taxes added at checkout",
};

use super::billing_model::SpendCap;

/// A metered part of the plan.
pub struct Meter {
    pub label: &'static str,
    pub used: f64,
    pub included: f64,
    pub unit: &'static str,
    /// Price of each unit beyond the plan, or `None` when the plan stops at
    /// its limit.
    pub overage_price: Option<f64>,
    /// How many decimals the figures of this meter keep.
    pub decimals: u8,
}

pub struct Plan {
    pub name: &'static str,
    pub workspace: &'static str,
    pub monthly_price: f64,
    pub renews_on: &'static str,
    pub resets_in_days: u32,
}

pub struct CapBounds {
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

pub const PLAN: Plan = Plan {
    name: "Growth plan",
    workspace: "Fernhollow Studio",
    monthly_price: 99.0,
    renews_on: "Nov 30",
    resets_in_days: 12,
};

pub const CAP_BOUNDS: CapBounds = CapBounds {
    min: 0.0,
    max: 500.0,
    step: 10.0,
};

pub const INITIAL_CAP: SpendCap = SpendCap {
    amount: 100.0,
    is_capped: true,
};

pub const METERS: &[Meter] = &[
    Meter {
        label: "Seats",
        used: 18.0,
        included: 25.0,
        unit: "seats",
        overage_price: None,
        decimals: 0,
    },
    Meter {
        label: "File storage",
        used: 61.4,
        included: 100.0,
        unit: "GB",
        overage_price: None,
        decimals: 1,
    },
    Meter {
        label: "Automation runs",
        used: 13450.0,
        included: 10000.0,
        unit: "runs",
        overage_price: Some(0.01),
        decimals: 0,
    },
    Meter {
        label: "Guest viewers",
        used: 54.0,
        included: 50.0,
        unit: "guests",
        overage_price: Some(3.5),
        decimals: 0,
    },
];

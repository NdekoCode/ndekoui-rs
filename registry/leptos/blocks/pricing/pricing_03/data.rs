#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BillingPeriod {
    Monthly,
    Yearly,
}

#[derive(Debug, PartialEq)]
pub struct Plan {
    pub id: &'static str,
    pub name: &'static str,
    /// Per seat and per month, billed every month.
    pub monthly_seat_price: f64,
    /// Per seat and per month, billed once a year.
    pub yearly_seat_price: f64,
    pub max_seats: f64,
    pub included_hours_per_seat: f64,
    /// For each hour recorded past what the seats include.
    pub price_per_extra_hour: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Range {
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

pub const PLANS: &[Plan] = &[
    Plan {
        id: "starter",
        name: "Starter",
        monthly_seat_price: 10.0,
        yearly_seat_price: 8.0,
        max_seats: 10.0,
        included_hours_per_seat: 10.0,
        price_per_extra_hour: 0.8,
    },
    Plan {
        id: "team",
        name: "Team",
        monthly_seat_price: 18.0,
        yearly_seat_price: 15.0,
        max_seats: 40.0,
        included_hours_per_seat: 25.0,
        price_per_extra_hour: 0.6,
    },
    Plan {
        id: "scale",
        name: "Scale",
        monthly_seat_price: 30.0,
        yearly_seat_price: 25.0,
        max_seats: 100.0,
        included_hours_per_seat: 60.0,
        price_per_extra_hour: 0.4,
    },
];

pub const SEAT_RANGE: Range = Range {
    min: 1.0,
    max: 100.0,
    step: 1.0,
};

pub const HOUR_RANGE: Range = Range {
    min: 0.0,
    max: 80.0,
    step: 1.0,
};

pub struct Start {
    pub seats: f64,
    pub hours_per_person: f64,
    pub period: BillingPeriod,
}

pub const START: Start = Start {
    seats: 6.0,
    hours_per_person: 12.0,
    period: BillingPeriod::Monthly,
};

pub struct Section {
    pub title: &'static str,
    pub description: &'static str,
    pub footnote: &'static str,
}

pub const SECTION: Section = Section {
    title: "One seat per person, with recording hours in every seat",
    description: "Echoleaf records and transcribes your meetings. Set how many people use it and how long each one records, and the plan that fits moves under your numbers.",
    footnote: "Illustrative prices in US dollars for an example app, taxes added at checkout",
};

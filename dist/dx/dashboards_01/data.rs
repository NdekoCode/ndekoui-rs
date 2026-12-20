/// The stretch of time the overview covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeriodId {
    Days,
    Weeks,
    Months,
}

impl PeriodId {
    /// The value of the period's tab.
    pub const fn value(self) -> &'static str {
        match self {
            Self::Days => "days",
            Self::Weeks => "weeks",
            Self::Months => "months",
        }
    }
}

/// The figure the chart draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetricId {
    Tracked,
    Closed,
    Billable,
    Review,
}

impl MetricId {
    /// The value of the figure's tab.
    pub const fn value(self) -> &'static str {
        match self {
            Self::Tracked => "tracked",
            Self::Closed => "closed",
            Self::Billable => "billable",
            Self::Review => "review",
        }
    }
}

pub struct PeriodPoint {
    pub axis_label: &'static str,
    pub label: &'static str,
}

pub struct Period {
    pub id: PeriodId,
    pub switch_label: &'static str,
    pub label: &'static str,
    pub unit_plural: &'static str,
    pub per_unit: &'static str,
    pub file_slug: &'static str,
    pub points: &'static [PeriodPoint],
}

/// How the points of a period add up to the figure of the band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aggregate {
    Sum,
    Average,
}

/// How the figure is compared with the previous period.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Percent,
    Points,
    HoursLowerIsBetter,
}

#[derive(PartialEq)]
pub struct MetricDefinition {
    pub id: MetricId,
    pub label: &'static str,
    pub chart_title: &'static str,
    pub csv_heading: &'static str,
    pub aggregate: Aggregate,
    pub change: Change,
    pub suffix: &'static str,
}

pub struct MetricSeries {
    pub values: &'static [f64],
    pub previous_total: f64,
}

pub struct Workspace {
    pub name: &'static str,
    pub people_count: usize,
}

pub const WORKSPACE: Workspace = Workspace {
    name: "Tidewell Studio",
    people_count: 14,
};

pub static PERIODS: [Period; 3] = [
    Period {
        id: PeriodId::Days,
        switch_label: "Days",
        label: "Last 12 working days",
        unit_plural: "working days",
        per_unit: "per working day",
        file_slug: "last-12-working-days",
        points: &[
            PeriodPoint {
                axis_label: "20 Oct",
                label: "Tuesday 20 October",
            },
            PeriodPoint {
                axis_label: "21 Oct",
                label: "Wednesday 21 October",
            },
            PeriodPoint {
                axis_label: "22 Oct",
                label: "Thursday 22 October",
            },
            PeriodPoint {
                axis_label: "23 Oct",
                label: "Friday 23 October",
            },
            PeriodPoint {
                axis_label: "26 Oct",
                label: "Monday 26 October",
            },
            PeriodPoint {
                axis_label: "27 Oct",
                label: "Tuesday 27 October",
            },
            PeriodPoint {
                axis_label: "28 Oct",
                label: "Wednesday 28 October",
            },
            PeriodPoint {
                axis_label: "29 Oct",
                label: "Thursday 29 October",
            },
            PeriodPoint {
                axis_label: "30 Oct",
                label: "Friday 30 October",
            },
            PeriodPoint {
                axis_label: "2 Nov",
                label: "Monday 2 November",
            },
            PeriodPoint {
                axis_label: "3 Nov",
                label: "Tuesday 3 November",
            },
            PeriodPoint {
                axis_label: "4 Nov",
                label: "Wednesday 4 November",
            },
        ],
    },
    Period {
        id: PeriodId::Weeks,
        switch_label: "Weeks",
        label: "Last 12 weeks",
        unit_plural: "weeks",
        per_unit: "per week",
        file_slug: "last-12-weeks",
        points: &[
            PeriodPoint {
                axis_label: "W33",
                label: "Week 33, 10 to 16 August",
            },
            PeriodPoint {
                axis_label: "W34",
                label: "Week 34, 17 to 23 August",
            },
            PeriodPoint {
                axis_label: "W35",
                label: "Week 35, 24 to 30 August",
            },
            PeriodPoint {
                axis_label: "W36",
                label: "Week 36, 31 August to 6 September",
            },
            PeriodPoint {
                axis_label: "W37",
                label: "Week 37, 7 to 13 September",
            },
            PeriodPoint {
                axis_label: "W38",
                label: "Week 38, 14 to 20 September",
            },
            PeriodPoint {
                axis_label: "W39",
                label: "Week 39, 21 to 27 September",
            },
            PeriodPoint {
                axis_label: "W40",
                label: "Week 40, 28 September to 4 October",
            },
            PeriodPoint {
                axis_label: "W41",
                label: "Week 41, 5 to 11 October",
            },
            PeriodPoint {
                axis_label: "W42",
                label: "Week 42, 12 to 18 October",
            },
            PeriodPoint {
                axis_label: "W43",
                label: "Week 43, 19 to 25 October",
            },
            PeriodPoint {
                axis_label: "W44",
                label: "Week 44, 26 October to 1 November",
            },
        ],
    },
    Period {
        id: PeriodId::Months,
        switch_label: "Months",
        label: "Last 12 months",
        unit_plural: "months",
        per_unit: "per month",
        file_slug: "last-12-months",
        points: &[
            PeriodPoint {
                axis_label: "Nov",
                label: "November 2025",
            },
            PeriodPoint {
                axis_label: "Dec",
                label: "December 2025",
            },
            PeriodPoint {
                axis_label: "Jan",
                label: "January 2026",
            },
            PeriodPoint {
                axis_label: "Feb",
                label: "February 2026",
            },
            PeriodPoint {
                axis_label: "Mar",
                label: "March 2026",
            },
            PeriodPoint {
                axis_label: "Apr",
                label: "April 2026",
            },
            PeriodPoint {
                axis_label: "May",
                label: "May 2026",
            },
            PeriodPoint {
                axis_label: "Jun",
                label: "June 2026",
            },
            PeriodPoint {
                axis_label: "Jul",
                label: "July 2026",
            },
            PeriodPoint {
                axis_label: "Aug",
                label: "August 2026",
            },
            PeriodPoint {
                axis_label: "Sep",
                label: "September 2026",
            },
            PeriodPoint {
                axis_label: "Oct",
                label: "October 2026",
            },
        ],
    },
];

pub static METRICS: [MetricDefinition; 4] = [
    MetricDefinition {
        id: MetricId::Tracked,
        label: "Tracked time",
        chart_title: "Hours tracked",
        csv_heading: "Tracked time (hours)",
        aggregate: Aggregate::Sum,
        change: Change::Percent,
        suffix: "h",
    },
    MetricDefinition {
        id: MetricId::Closed,
        label: "Tasks closed",
        chart_title: "Tasks closed",
        csv_heading: "Tasks closed",
        aggregate: Aggregate::Sum,
        change: Change::Percent,
        suffix: "",
    },
    MetricDefinition {
        id: MetricId::Billable,
        label: "Billable share",
        chart_title: "Billable share of tracked time",
        csv_heading: "Billable share (%)",
        aggregate: Aggregate::Average,
        change: Change::Points,
        suffix: "%",
    },
    MetricDefinition {
        id: MetricId::Review,
        label: "Time in review",
        chart_title: "Average time in review",
        csv_heading: "Time in review (hours)",
        aggregate: Aggregate::Average,
        change: Change::HoursLowerIsBetter,
        suffix: "h",
    },
];

/// The values of one figure over one period, and its total over the period before.
pub fn series_of(period_id: PeriodId, metric_id: MetricId) -> MetricSeries {
    match (period_id, metric_id) {
        (PeriodId::Days, MetricId::Tracked) => MetricSeries {
            values: &[
                78.0, 84.0, 81.0, 69.0, 88.0, 91.0, 86.0, 72.0, 80.0, 93.0, 89.0, 85.0,
            ],
            previous_total: 948.0,
        },
        (PeriodId::Days, MetricId::Closed) => MetricSeries {
            values: &[
                14.0, 17.0, 12.0, 9.0, 19.0, 21.0, 16.0, 11.0, 15.0, 22.0, 18.0, 17.0,
            ],
            previous_total: 176.0,
        },
        (PeriodId::Days, MetricId::Billable) => MetricSeries {
            values: &[
                66.0, 71.0, 69.0, 64.0, 72.0, 74.0, 70.0, 65.0, 68.0, 75.0, 73.0, 71.0,
            ],
            previous_total: 67.0,
        },
        (PeriodId::Days, MetricId::Review) => MetricSeries {
            values: &[
                9.0, 7.0, 11.0, 14.0, 8.0, 6.0, 9.0, 12.0, 10.0, 7.0, 8.0, 9.0,
            ],
            previous_total: 11.0,
        },
        (PeriodId::Weeks, MetricId::Tracked) => MetricSeries {
            values: &[
                402.0, 418.0, 436.0, 391.0, 447.0, 452.0, 438.0, 429.0, 461.0, 455.0, 470.0, 444.0,
            ],
            previous_total: 5120.0,
        },
        (PeriodId::Weeks, MetricId::Closed) => MetricSeries {
            values: &[
                71.0, 78.0, 84.0, 66.0, 90.0, 88.0, 79.0, 83.0, 95.0, 87.0, 102.0, 91.0,
            ],
            previous_total: 1046.0,
        },
        (PeriodId::Weeks, MetricId::Billable) => MetricSeries {
            values: &[
                63.0, 65.0, 68.0, 61.0, 70.0, 69.0, 67.0, 66.0, 71.0, 70.0, 72.0, 69.0,
            ],
            previous_total: 66.0,
        },
        (PeriodId::Weeks, MetricId::Review) => MetricSeries {
            values: &[
                16.0, 14.0, 13.0, 18.0, 12.0, 11.0, 13.0, 12.0, 10.0, 11.0, 9.0, 10.0,
            ],
            previous_total: 15.0,
        },
        (PeriodId::Months, MetricId::Tracked) => MetricSeries {
            values: &[
                1710.0, 1520.0, 1880.0, 1840.0, 1795.0, 1905.0, 1870.0, 1610.0, 1490.0, 1930.0,
                1985.0, 2010.0,
            ],
            previous_total: 20180.0,
        },
        (PeriodId::Months, MetricId::Closed) => MetricSeries {
            values: &[
                312.0, 268.0, 344.0, 351.0, 330.0, 372.0, 365.0, 290.0, 274.0, 381.0, 398.0, 412.0,
            ],
            previous_total: 3720.0,
        },
        (PeriodId::Months, MetricId::Billable) => MetricSeries {
            values: &[
                61.0, 58.0, 64.0, 63.0, 62.0, 66.0, 65.0, 59.0, 57.0, 67.0, 68.0, 69.0,
            ],
            previous_total: 61.0,
        },
        (PeriodId::Months, MetricId::Review) => MetricSeries {
            values: &[
                22.0, 25.0, 19.0, 18.0, 17.0, 16.0, 15.0, 19.0, 21.0, 14.0, 12.0, 11.0,
            ],
            previous_total: 21.0,
        },
    }
}

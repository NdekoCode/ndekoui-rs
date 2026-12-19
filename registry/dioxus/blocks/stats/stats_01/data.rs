#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PeriodId {
    Days90,
    Months12,
}

pub struct Period {
    pub id: PeriodId,
    /// The id as ndekoui writes it, the value of its toggle.
    pub value: &'static str,
    pub label: &'static str,
    pub spoken: &'static str,
    pub trend_point_name: &'static str,
}

pub const PERIODS: &[Period] = &[
    Period {
        id: PeriodId::Days90,
        value: "90d",
        label: "Last 90 days",
        spoken: "the last 90 days",
        trend_point_name: "Week",
    },
    Period {
        id: PeriodId::Months12,
        value: "12m",
        label: "Last 12 months",
        spoken: "the last 12 months",
        trend_point_name: "Month",
    },
];

/// One value per period, as React's `Record<PeriodId, T>`.
#[derive(Clone, Copy, PartialEq)]
pub struct ByPeriod<T: Copy> {
    pub days_90: T,
    pub months_12: T,
}

impl<T: Copy> ByPeriod<T> {
    pub fn of(&self, period: PeriodId) -> T {
        match period {
            PeriodId::Days90 => self.days_90,
            PeriodId::Months12 => self.months_12,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Reading {
    pub value: f64,
    pub context: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FigureId {
    Reply,
    Handoff,
    Drafts,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Figure {
    pub label: &'static str,
    pub detail: &'static str,
    pub suffix: &'static str,
    pub fraction_digits: u8,
    pub readings: ByPeriod<Reading>,
}

pub struct Section {
    pub label: &'static str,
    pub title: &'static str,
    pub lead: &'static str,
    pub source: &'static str,
}

pub const SECTION: Section = Section {
    label: "In numbers",
    title: "What changes when every reply arrives drafted",
    lead: "Three figures from support teams on Tidewell, each with what sits behind it.",
    source: "Source: replace with the report these figures come from and its dates. Every figure here is illustrative.",
};

/// Invented figures. Each headline value agrees with the proof drawn under it.
pub const REPLY: Figure = Figure {
    label: "Median first reply",
    detail: "From the moment a ticket arrives to the first answer the customer reads",
    suffix: " min",
    fraction_digits: 1,
    readings: ByPeriod {
        days_90: Reading {
            value: 3.8,
            context: "Down from 5.0 min in the 90 days before",
        },
        months_12: Reading {
            value: 5.6,
            context: "Down from 11.6 min in the 12 months before",
        },
    },
};

pub const HANDOFF: Figure = Figure {
    label: "Resolved without a handoff",
    detail: "Tickets closed by the first person who opened them",
    suffix: "%",
    fraction_digits: 0,
    readings: ByPeriod {
        days_90: Reading {
            value: 68.0,
            context: "Up from 61% in the 90 days before",
        },
        months_12: Reading {
            value: 59.0,
            context: "Up from 44% in the 12 months before",
        },
    },
};

pub const DRAFTS: Figure = Figure {
    label: "Drafts sent as written",
    detail: "Replies sent without a word changed, out of every reply drafted",
    suffix: "%",
    fraction_digits: 0,
    readings: ByPeriod {
        days_90: Reading {
            value: 81.0,
            context: "Up from 70% in the 90 days before",
        },
        months_12: Reading {
            value: 74.0,
            context: "Up from 52% in the first month",
        },
    },
};

pub const FIGURES: [Figure; 3] = [REPLY, HANDOFF, DRAFTS];

/// Median first reply in minutes: one point a week over 90 days, one a month over 12 months.
pub const REPLY_TREND: ByPeriod<&'static [f64]> = ByPeriod {
    days_90: &[4.6, 4.4, 4.3, 4.1, 4.0, 3.9, 3.8, 3.8, 3.7, 3.6, 3.5, 3.4],
    months_12: &[8.9, 8.1, 7.2, 6.5, 6.0, 5.7, 5.4, 5.0, 4.6, 4.3, 4.0, 3.8],
};

pub const REPLY_TREND_MAX: f64 = 10.0;

pub const WEEKDAYS: &[&str] = &["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// Share of tickets resolved without a handoff, by day of the week. Their mean is the headline.
pub const HANDOFF_BY_WEEKDAY: ByPeriod<&'static [f64]> = ByPeriod {
    days_90: &[67.0, 71.0, 72.0, 70.0, 69.0, 65.0, 62.0],
    months_12: &[58.0, 61.0, 62.0, 60.0, 59.0, 56.0, 57.0],
};

pub const EDIT_BUCKETS: &[&str] = &["No change", "1 to 5 words", "6 to 20 words", "Rewritten"];

/// How much people change a draft before sending it. The first bucket is the headline.
pub const EDIT_SHARES: ByPeriod<&'static [f64]> = ByPeriod {
    days_90: &[81.0, 12.0, 5.0, 2.0],
    months_12: &[74.0, 15.0, 7.0, 4.0],
};

pub fn period_of(id: PeriodId) -> &'static Period {
    let found = PERIODS.iter().find(|candidate| candidate.id == id);
    let Some(period) = found else {
        return &PERIODS[0];
    };
    period
}

/// The period whose toggle value is `value`.
pub fn period_id_of(value: &str) -> Option<PeriodId> {
    let found = PERIODS.iter().find(|candidate| candidate.value == value);
    let period = found?;
    Some(period.id)
}

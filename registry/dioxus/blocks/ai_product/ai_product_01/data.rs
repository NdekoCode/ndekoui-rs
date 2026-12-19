use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::brand_logos::BrandSlug;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PeriodId {
    Today,
    Week,
    Month,
}

impl PeriodId {
    /// The id as the tabs write it.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Today => "today",
            Self::Week => "week",
            Self::Month => "month",
        }
    }

    /// The tab the demonstration presses to pick the period.
    pub const fn press(self) -> &'static str {
        match self {
            Self::Today => "period-today",
            Self::Week => "period-week",
            Self::Month => "period-month",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Period {
    pub id: PeriodId,
    pub label: &'static str,
    pub spoken: &'static str,
    pub chart_title: &'static str,
    pub chart_labels: [&'static str; 3],
}

pub const PERIODS: [Period; 3] = [
    Period {
        id: PeriodId::Today,
        label: "Today",
        spoken: "today",
        chart_title: "Credits by hour",
        chart_labels: ["00:00", "09:00", "17:00"],
    },
    Period {
        id: PeriodId::Week,
        label: "This week",
        spoken: "this week",
        chart_title: "Credits by day",
        chart_labels: ["Mon", "Wed", "Fri"],
    },
    Period {
        id: PeriodId::Month,
        label: "This month",
        spoken: "this month",
        chart_title: "Credits by day",
        chart_labels: ["Day 1", "Day 7", "Day 13"],
    },
];

pub struct Workspace {
    pub name: &'static str,
    pub plan: &'static str,
}

pub const WORKSPACE: Workspace = Workspace {
    name: "Kasai Freight",
    plan: "Team plan",
};

#[derive(Clone, Copy, PartialEq)]
pub struct Model {
    pub name: &'static str,
    pub brand: BrandSlug,
    pub series: SeriesSlot,
}

/// The models, in the order of every `by_model` figure.
pub const MODELS: [Model; 4] = [
    Model {
        name: "Claude",
        brand: BrandSlug::Claude,
        series: SeriesSlot::One,
    },
    Model {
        name: "Gemini",
        brand: BrandSlug::Gemini,
        series: SeriesSlot::Two,
    },
    Model {
        name: "ChatGPT",
        brand: BrandSlug::OpenAi,
        series: SeriesSlot::Three,
    },
    Model {
        name: "Mistral",
        brand: BrandSlug::Mistral,
        series: SeriesSlot::Four,
    },
];

/// The credits each model used, in the order of `MODELS`.
pub type ByModel = [u32; 4];

#[derive(Clone, Copy, PartialEq)]
pub struct Usage {
    pub limit: u32,
    pub by_model: ByModel,
    pub chart: &'static [u32],
    pub upgrade: Option<&'static str>,
}

// Every figure is invented. For each period the credits by model and the
// bars add up to the same total.

const TODAY_USAGE: Usage = Usage {
    limit: 250,
    by_model: [84, 46, 38, 12],
    chart: &[
        0, 0, 0, 0, 0, 0, 2, 6, 14, 22, 26, 20, 12, 18, 24, 20, 10, 6,
    ],
    upgrade: None,
};

const WEEK_USAGE: Usage = Usage {
    limit: 1400,
    by_model: [520, 290, 250, 90],
    chart: &[230, 260, 240, 240, 180],
    upgrade: Some("Four fifths of this week is used. Scale adds 10,000 credits a month"),
};

const MONTH_USAGE: Usage = Usage {
    limit: 5000,
    by_model: [1980, 1150, 900, 320],
    chart: &[
        150, 470, 500, 480, 460, 420, 330, 390, 230, 260, 240, 240, 180,
    ],
    upgrade: Some(
        "At this pace the credits run out in two days. Scale adds 10,000 credits a month",
    ),
};

pub const fn usage_of(id: PeriodId) -> Usage {
    match id {
        PeriodId::Today => TODAY_USAGE,
        PeriodId::Week => WEEK_USAGE,
        PeriodId::Month => MONTH_USAGE,
    }
}

/// The upgrade line, or the month's while the notice folds away.
pub fn upgrade_line_of(usage: &Usage) -> &'static str {
    if let Some(line) = usage.upgrade {
        return line;
    }
    MONTH_USAGE.upgrade.unwrap_or_default()
}

pub const NEAR_LIMIT_SHARE: f64 = 0.8;

#[derive(Clone, Copy, PartialEq)]
pub struct Limit {
    pub label: &'static str,
    pub used: f64,
    pub max: f64,
    pub unit: &'static str,
}

pub const LIMITS: [Limit; 4] = [
    Limit {
        label: "Agents",
        used: 4.0,
        max: 5.0,
        unit: "",
    },
    Limit {
        label: "Seats",
        used: 9.0,
        max: 10.0,
        unit: "",
    },
    Limit {
        label: "Connected apps",
        used: 7.0,
        max: 12.0,
        unit: "",
    },
    Limit {
        label: "Stored files",
        used: 3.2,
        max: 5.0,
        unit: " GB",
    },
];

pub fn period_of(id: PeriodId) -> Period {
    let found = PERIODS.iter().find(|candidate| candidate.id == id);
    let Some(period) = found else {
        return PERIODS[0];
    };
    *period
}

pub fn used_of(usage: &Usage) -> u32 {
    usage.by_model.iter().sum()
}

pub fn share_of(used: f64, limit: f64) -> f64 {
    if limit <= 0.0 {
        return 0.0;
    }
    let share = used / limit;
    share.min(1.0)
}

pub fn is_near_limit(share: f64) -> bool {
    share >= NEAR_LIMIT_SHARE
}

pub fn percent_of(share: f64) -> f64 {
    let percent = share * 100.0;
    (percent + 0.5).floor()
}

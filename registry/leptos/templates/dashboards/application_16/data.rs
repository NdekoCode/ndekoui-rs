use ndekoui_leptos::icons::{
    CalendarIcon, ChartBarIcon, FilterIcon, HomeIcon, Icon, LineChartIcon, RocketIcon, UsersIcon,
};

use crate::components::lib::agent_run::SeriesSlot;

pub struct Brand {
    pub name: &'static str,
}

pub const BRAND: Brand = Brand { name: "Tarnbrook" };

pub struct TeamMember {
    pub name: &'static str,
    pub role: &'static str,
}

pub const MARKETING_LEAD: TeamMember = TeamMember {
    name: "Mireille Kabasele",
    role: "Marketing lead",
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionId {
    Overview,
    Leads,
    Traffic,
    Channels,
    Funnel,
    Week,
    Campaigns,
}

impl SectionId {
    /// The `data-section` of the card the section scrolls to.
    pub fn value(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Leads => "leads",
            Self::Traffic => "traffic",
            Self::Channels => "channels",
            Self::Funnel => "funnel",
            Self::Week => "week",
            Self::Campaigns => "campaigns",
        }
    }
}

pub struct NavItem {
    pub id: SectionId,
    pub label: &'static str,
    pub icon: Icon,
}

pub struct NavGroup {
    pub label: &'static str,
    pub items: &'static [NavItem],
}

pub const NAV_GROUPS: &[NavGroup] = &[
    NavGroup {
        label: "Reports",
        items: &[
            NavItem {
                id: SectionId::Overview,
                label: "Overview",
                icon: HomeIcon,
            },
            NavItem {
                id: SectionId::Leads,
                label: "Leads",
                icon: UsersIcon,
            },
            NavItem {
                id: SectionId::Traffic,
                label: "Traffic",
                icon: LineChartIcon,
            },
            NavItem {
                id: SectionId::Channels,
                label: "Channels",
                icon: ChartBarIcon,
            },
            NavItem {
                id: SectionId::Funnel,
                label: "Funnel",
                icon: FilterIcon,
            },
        ],
    },
    NavGroup {
        label: "Plan",
        items: &[
            NavItem {
                id: SectionId::Week,
                label: "This week",
                icon: CalendarIcon,
            },
            NavItem {
                id: SectionId::Campaigns,
                label: "Campaigns",
                icon: RocketIcon,
            },
        ],
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeriodId {
    ThreeMonths,
    SixMonths,
    TwelveMonths,
}

impl PeriodId {
    /// The value of the period's segment.
    pub fn value(self) -> &'static str {
        match self {
            Self::ThreeMonths => "3m",
            Self::SixMonths => "6m",
            Self::TwelveMonths => "12m",
        }
    }

    /// The place of the period in `PERIODS`, and in every per-period list.
    pub fn index(self) -> usize {
        match self {
            Self::ThreeMonths => 0,
            Self::SixMonths => 1,
            Self::TwelveMonths => 2,
        }
    }
}

pub struct PeriodOption {
    pub value: PeriodId,
    pub label: &'static str,
    pub months: usize,
}

pub static PERIODS: [PeriodOption; 3] = [
    PeriodOption {
        value: PeriodId::ThreeMonths,
        label: "3 months",
        months: 3,
    },
    PeriodOption {
        value: PeriodId::SixMonths,
        label: "6 months",
        months: 6,
    },
    PeriodOption {
        value: PeriodId::TwelveMonths,
        label: "12 months",
        months: 12,
    },
];

pub fn period_of(id: PeriodId) -> &'static PeriodOption {
    &PERIODS[id.index()]
}

/// The period a segment's value names, or the default one.
pub fn period_from_value(value: &str) -> PeriodId {
    let mut periods = PERIODS.iter();
    let found = periods.find(|candidate| candidate.value.value() == value);
    let Some(period) = found else {
        return PeriodId::SixMonths;
    };
    period.value
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelId {
    Search,
    Social,
    Email,
}

pub struct Channel {
    pub id: ChannelId,
    pub name: &'static str,
    pub series: SeriesSlot,
}

pub static CHANNELS: [Channel; 3] = [
    Channel {
        id: ChannelId::Search,
        name: "Search",
        series: SeriesSlot::One,
    },
    Channel {
        id: ChannelId::Social,
        name: "Social",
        series: SeriesSlot::Two,
    },
    Channel {
        id: ChannelId::Email,
        name: "Email",
        series: SeriesSlot::Three,
    },
];

pub fn channel_of(id: ChannelId) -> &'static Channel {
    let mut channels = CHANNELS.iter();
    let found = channels.find(|candidate| candidate.id == id);
    found.unwrap_or(&CHANNELS[0])
}

pub struct Origin {
    pub name: &'static str,
    pub series: SeriesSlot,
}

pub static ORIGINS: [Origin; 5] = [
    Origin {
        name: "Search",
        series: SeriesSlot::One,
    },
    Origin {
        name: "Social",
        series: SeriesSlot::Two,
    },
    Origin {
        name: "Email",
        series: SeriesSlot::Three,
    },
    Origin {
        name: "Referral",
        series: SeriesSlot::Four,
    },
    Origin {
        name: "Events",
        series: SeriesSlot::Five,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoalId {
    Leads,
    Demos,
    Signups,
}

pub struct Goal {
    pub id: GoalId,
    pub label: &'static str,
    pub noun: &'static str,
    /// The target of each period, in the order of `PERIODS`.
    pub targets: [f64; 3],
}

pub static GOALS: [Goal; 3] = [
    Goal {
        id: GoalId::Leads,
        label: "Leads",
        noun: "leads",
        targets: [1800.0, 4400.0, 9800.0],
    },
    Goal {
        id: GoalId::Demos,
        label: "Demo bookings",
        noun: "demos",
        targets: [500.0, 640.0, 1800.0],
    },
    Goal {
        id: GoalId::Signups,
        label: "Newsletter signups",
        noun: "signups",
        targets: [1400.0, 2200.0, 3500.0],
    },
];

pub struct Stage {
    pub label: &'static str,
}

pub static STAGES: [Stage; 4] = [
    Stage { label: "Leads" },
    Stage { label: "Qualified" },
    Stage {
        label: "Opportunities",
    },
    Stage { label: "Customers" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CampaignStatus {
    Live,
    Paused,
}

pub struct Campaign {
    pub id: &'static str,
    pub name: &'static str,
    pub channel: ChannelId,
    pub status: CampaignStatus,
    /// How many of the last twenty-four months the campaign has been running.
    pub age_months: usize,
    pub monthly_spend: f64,
    pub monthly_clicks: f64,
    pub monthly_leads: f64,
    /// The days of the current week it runs on, Monday first. A campaign not running this week
    /// has none.
    pub week_from: Option<usize>,
    pub week_to: Option<usize>,
}

pub static CAMPAIGNS: [Campaign; 9] = [
    Campaign {
        id: "brand-keywords",
        name: "Brand keywords",
        channel: ChannelId::Search,
        status: CampaignStatus::Live,
        age_months: 24,
        monthly_spend: 3200.0,
        monthly_clicks: 5200.0,
        monthly_leads: 118.0,
        week_from: Some(0),
        week_to: Some(6),
    },
    Campaign {
        id: "competitor-terms",
        name: "Competitor terms",
        channel: ChannelId::Search,
        status: CampaignStatus::Live,
        age_months: 20,
        monthly_spend: 2400.0,
        monthly_clicks: 2900.0,
        monthly_leads: 54.0,
        week_from: None,
        week_to: None,
    },
    Campaign {
        id: "local-intent",
        name: "Local intent, Kinshasa",
        channel: ChannelId::Search,
        status: CampaignStatus::Live,
        age_months: 4,
        monthly_spend: 1500.0,
        monthly_clicks: 2400.0,
        monthly_leads: 71.0,
        week_from: None,
        week_to: None,
    },
    Campaign {
        id: "creator-takeover",
        name: "Creator takeover",
        channel: ChannelId::Social,
        status: CampaignStatus::Live,
        age_months: 10,
        monthly_spend: 2800.0,
        monthly_clicks: 3600.0,
        monthly_leads: 62.0,
        week_from: Some(2),
        week_to: Some(4),
    },
    Campaign {
        id: "retargeting-stories",
        name: "Retargeting stories",
        channel: ChannelId::Social,
        status: CampaignStatus::Paused,
        age_months: 19,
        monthly_spend: 1800.0,
        monthly_clicks: 2500.0,
        monthly_leads: 41.0,
        week_from: None,
        week_to: None,
    },
    Campaign {
        id: "community-ads",
        name: "Community ads, Goma",
        channel: ChannelId::Social,
        status: CampaignStatus::Live,
        age_months: 2,
        monthly_spend: 1200.0,
        monthly_clicks: 1900.0,
        monthly_leads: 38.0,
        week_from: Some(4),
        week_to: Some(6),
    },
    Campaign {
        id: "weekly-digest",
        name: "Weekly digest",
        channel: ChannelId::Email,
        status: CampaignStatus::Live,
        age_months: 24,
        monthly_spend: 600.0,
        monthly_clicks: 2800.0,
        monthly_leads: 49.0,
        week_from: Some(3),
        week_to: Some(3),
    },
    Campaign {
        id: "winback-series",
        name: "Winback series",
        channel: ChannelId::Email,
        status: CampaignStatus::Live,
        age_months: 6,
        monthly_spend: 450.0,
        monthly_clicks: 1100.0,
        monthly_leads: 33.0,
        week_from: Some(0),
        week_to: Some(2),
    },
    Campaign {
        id: "onboarding-drip",
        name: "Onboarding drip",
        channel: ChannelId::Email,
        status: CampaignStatus::Live,
        age_months: 21,
        monthly_spend: 380.0,
        monthly_clicks: 900.0,
        monthly_leads: 27.0,
        week_from: None,
        week_to: None,
    },
];

pub fn campaign_of(id: &str) -> &'static Campaign {
    let mut campaigns = CAMPAIGNS.iter();
    let found = campaigns.find(|candidate| candidate.id == id);
    found.unwrap_or(&CAMPAIGNS[0])
}

pub struct WeekDay {
    pub index: usize,
    pub weekday: &'static str,
    pub day_of_month: u32,
}

pub const TODAY_INDEX: usize = 4;

/// The week the strip shows starts on a fixed Monday, 9 November 2026, so the server and the
/// browser draw the same dates.
pub static WEEK: [WeekDay; 7] = [
    WeekDay {
        index: 0,
        weekday: "Mon",
        day_of_month: 9,
    },
    WeekDay {
        index: 1,
        weekday: "Tue",
        day_of_month: 10,
    },
    WeekDay {
        index: 2,
        weekday: "Wed",
        day_of_month: 11,
    },
    WeekDay {
        index: 3,
        weekday: "Thu",
        day_of_month: 12,
    },
    WeekDay {
        index: 4,
        weekday: "Fri",
        day_of_month: 13,
    },
    WeekDay {
        index: 5,
        weekday: "Sat",
        day_of_month: 14,
    },
    WeekDay {
        index: 6,
        weekday: "Sun",
        day_of_month: 15,
    },
];

pub const WEEK_RANGE: &str = "Nov 9 to 15";

pub const DEMO_CAMPAIGN: &str = "creator-takeover";

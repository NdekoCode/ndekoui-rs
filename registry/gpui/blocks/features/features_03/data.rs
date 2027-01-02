use ndekoui_gpui::icons::{CalendarIcon, ChartLineIcon, Icon, LayoutGridIcon, ZapIcon};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum FeatureId {
    Boards,
    Timeline,
    Automations,
    Reports,
}

pub struct Feature {
    pub id: FeatureId,
    pub icon: Icon,
    pub title: &'static str,
    pub description: &'static str,
}

#[derive(Clone)]
pub struct Section {
    pub title: &'static str,
    pub description: &'static str,
}

pub const SECTION: Section = Section {
    title: "Board, timeline, rules and report on the same cards",
    description: "Every view reads the same cards, so a date moved on the timeline is already moved on the board.",
};

pub const FEATURES: &[Feature] = &[
    Feature {
        id: FeatureId::Boards,
        icon: LayoutGridIcon,
        title: "Boards",
        description: "Lanes for each stage, with owners and labels on every card",
    },
    Feature {
        id: FeatureId::Timeline,
        icon: CalendarIcon,
        title: "Timeline",
        description: "The same cards laid out on the week, so overlaps show early",
    },
    Feature {
        id: FeatureId::Automations,
        icon: ZapIcon,
        title: "Automations",
        description: "Rules that post, assign or move cards when something changes",
    },
    Feature {
        id: FeatureId::Reports,
        icon: ChartLineIcon,
        title: "Reports",
        description: "Where the hours of the week went, day by day",
    },
];

pub const DEFAULT_FEATURE_ID: FeatureId = FeatureId::Boards;

#[derive(Clone)]
pub struct MiniCard {
    pub title: &'static str,
    pub label: &'static str,
}

pub struct MiniLane {
    pub title: &'static str,
    pub cards: &'static [MiniCard],
}

pub const MINI_LANES: &[MiniLane] = &[
    MiniLane {
        title: "To do",
        cards: &[
            MiniCard {
                title: "Pricing page copy",
                label: "Copy",
            },
            MiniCard {
                title: "Launch photos",
                label: "Design",
            },
        ],
    },
    MiniLane {
        title: "In progress",
        cards: &[MiniCard {
            title: "Onboarding checklist",
            label: "Product",
        }],
    },
    MiniLane {
        title: "Done",
        cards: &[
            MiniCard {
                title: "Beta feedback notes",
                label: "Research",
            },
            MiniCard {
                title: "Press kit",
                label: "Design",
            },
        ],
    },
];

pub const WEEK_DAYS: &[&str] = &["Mon", "Tue", "Wed", "Thu", "Fri"];

#[derive(Clone)]
pub struct TimelineBar {
    pub title: &'static str,
    pub start_day: i16,
    pub day_count: u16,
}

pub const TIMELINE_BARS: &[TimelineBar] = &[
    TimelineBar {
        title: "Pricing page copy",
        start_day: 1,
        day_count: 2,
    },
    TimelineBar {
        title: "Onboarding checklist",
        start_day: 2,
        day_count: 3,
    },
    TimelineBar {
        title: "Launch photos",
        start_day: 3,
        day_count: 2,
    },
    TimelineBar {
        title: "Launch email",
        start_day: 4,
        day_count: 2,
    },
];

#[derive(Clone)]
pub struct Rule {
    pub name: &'static str,
    pub trigger_field: &'static str,
    pub trigger_value: &'static str,
    pub action: &'static str,
    pub channel: &'static str,
    pub runs_this_week: i32,
}

pub const RULE: Rule = Rule {
    name: "Announce finished work",
    trigger_field: "Status",
    trigger_value: "Done",
    action: "Post in",
    channel: "#launch",
    runs_this_week: 3,
};

#[derive(Clone)]
pub struct DayHours {
    pub day: &'static str,
    pub hours: f64,
}

pub const HOURS_BY_DAY: &[DayHours] = &[
    DayHours {
        day: "Mon",
        hours: 6.5,
    },
    DayHours {
        day: "Tue",
        hours: 7.5,
    },
    DayHours {
        day: "Wed",
        hours: 5.0,
    },
    DayHours {
        day: "Thu",
        hours: 8.0,
    },
    DayHours {
        day: "Fri",
        hours: 4.5,
    },
];

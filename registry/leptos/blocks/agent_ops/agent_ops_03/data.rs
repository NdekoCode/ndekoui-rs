pub const PRODUCT_NAME: &str = "Marlow";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceId {
    Models,
    Tools,
    Vectors,
    Runs,
}

impl ServiceId {
    /// The id as ndekoui writes it: `models`.
    pub const fn value(self) -> &'static str {
        match self {
            Self::Models => "models",
            Self::Tools => "tools",
            Self::Vectors => "vectors",
            Self::Runs => "runs",
        }
    }
}

const HOURS: usize = 24;

#[derive(Debug, PartialEq, Eq)]
pub struct Service {
    pub id: ServiceId,
    pub name: &'static str,
    /// What the response time is measured on.
    pub measure: &'static str,
    pub target_ms: u32,
    /// The top of the chart for this service.
    pub top_ms: u32,
    pub p50: [u32; HOURS],
    pub p95: [u32; HOURS],
}

// Response times over the last 24 hours, one value per hour. Illustrative:
// the values React's `seriesOf` gives each service.

const MODELS: Service = Service {
    id: ServiceId::Models,
    name: "Model endpoints",
    measure: "Time to first token",
    target_ms: 900,
    top_ms: 2400,
    p50: [
        426, 432, 400, 421, 421, 478, 530, 546, 593, 588, 603, 572, 567, 614, 598, 562, 556, 510,
        504, 504, 463, 468, 458, 432,
    ],
    p95: [
        615, 585, 641, 661, 766, 810, 838, 901, 876, 836, 883, 879, 877, 850, 771, 768, 750, 711,
        693, 691, 628, 634, 587, 608,
    ],
};

const TOOLS: Service = Service {
    id: ServiceId::Tools,
    name: "Tool gateway",
    measure: "Time per tool call",
    target_ms: 250,
    top_ms: 400,
    p50: [
        91, 110, 118, 131, 139, 130, 129, 133, 137, 135, 129, 115, 111, 101, 103, 100, 90, 88, 80,
        82, 75, 70, 77, 83,
    ],
    p95: [
        208, 230, 234, 230, 225, 222, 241, 227, 220, 207, 184, 180, 166, 165, 149, 134, 136, 128,
        117, 121, 115, 132, 156, 174,
    ],
};

const VECTORS: Service = Service {
    id: ServiceId::Vectors,
    name: "Vector store",
    measure: "Time per search",
    target_ms: 80,
    top_ms: 120,
    p50: [
        40, 42, 42, 41, 41, 39, 38, 38, 36, 36, 36, 33, 34, 34, 32, 32, 34, 33, 36, 36, 40, 43, 42,
        42,
    ],
    p95: [
        70, 66, 68, 70, 69, 70, 65, 65, 61, 58, 59, 57, 54, 55, 51, 51, 51, 48, 51, 53, 55, 60, 66,
        66,
    ],
};

const RUNS: Service = Service {
    id: ServiceId::Runs,
    name: "Agent runs",
    measure: "Time to first step",
    target_ms: 3000,
    top_ms: 5000,
    p50: [
        1473, 1442, 1317, 1323, 1212, 1228, 1201, 1095, 1100, 1008, 1060, 1036, 1067, 1246, 1378,
        1495, 1660, 1645, 1637, 1610, 1576, 1705, 1683, 1550,
    ],
    p95: [
        2920, 2820, 2545, 2525, 2460, 2325, 2260, 2245, 2030, 2045, 1885, 1950, 1970, 1875, 2070,
        2150, 2515, 2680, 2785, 3000, 2915, 2775, 2935, 2930,
    ],
};

pub static SERVICES: [Service; 4] = [MODELS, TOOLS, VECTORS, RUNS];

/// The model endpoints while the fault lasts: the last three hours of
/// both lines lift, p50 by 1.5 and p95 by 2.5.
pub static MODELS_DURING_FAULT: Service = Service {
    p50: [
        426, 432, 400, 421, 421, 478, 530, 546, 593, 588, 603, 572, 567, 614, 598, 562, 556, 510,
        504, 504, 463, 702, 687, 648,
    ],
    p95: [
        615, 585, 641, 661, 766, 810, 838, 901, 876, 836, 883, 879, 877, 850, 771, 768, 750, 711,
        693, 691, 628, 1585, 1468, 1520,
    ],
    ..MODELS
};

pub fn service_of(id: ServiceId) -> &'static Service {
    let found = SERVICES.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&SERVICES[0])
}

pub const DAY_COUNT: usize = 90;

pub const TODAY: usize = DAY_COUNT - 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DayStatus {
    Ok,
    Degraded,
    Outage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DayEvent {
    pub status: DayStatus,
    pub minutes: u32,
}

const NO_EVENT: DayEvent = DayEvent {
    status: DayStatus::Ok,
    minutes: 0,
};

const fn degraded(minutes: u32) -> DayEvent {
    DayEvent {
        status: DayStatus::Degraded,
        minutes,
    }
}

const fn outage(minutes: u32) -> DayEvent {
    DayEvent {
        status: DayStatus::Outage,
        minutes,
    }
}

/// The days with an incident, by their place in the last 90 days.
/// Illustrative.
static EVENTS: [(ServiceId, usize, DayEvent); 7] = [
    (ServiceId::Models, 23, degraded(18)),
    (ServiceId::Models, 61, degraded(41)),
    (ServiceId::Tools, 55, outage(12)),
    (ServiceId::Vectors, 12, degraded(9)),
    (ServiceId::Vectors, 74, degraded(33)),
    (ServiceId::Runs, 40, outage(6)),
    (ServiceId::Runs, 55, degraded(12)),
];

/// How long the fault of the demo slows the model endpoints today.
pub const FAULT_MINUTES: u32 = 31;

fn is_event_of(entry: &(ServiceId, usize, DayEvent), service_id: ServiceId, day: usize) -> bool {
    let (id, event_day, _) = *entry;
    let is_service = id == service_id;
    is_service && event_day == day
}

pub fn day_event_of(service_id: ServiceId, day: usize) -> DayEvent {
    let mut events = EVENTS.iter();
    let found = events.find(|entry| is_event_of(entry, service_id, day));
    let Some((_, _, event)) = found else {
        return NO_EVENT;
    };
    *event
}

const MINUTES_PER_DAY: u32 = 1440;

pub fn uptime_of(service_id: ServiceId, extra_minutes: u32) -> f64 {
    let mut lost_minutes = extra_minutes;
    for (id, _, event) in &EVENTS {
        if *id == service_id {
            lost_minutes += event.minutes;
        }
    }
    let total_minutes = DAY_COUNT as f64 * f64::from(MINUTES_PER_DAY);
    let lost_share = f64::from(lost_minutes) / total_minutes;
    let share = 1.0 - lost_share;
    share * 100.0
}

/// Where each month starts in the 90 days that end on 12 Nov 2026, with
/// the date of that first day and the month as `en-GB` shortens it.
static MONTH_STARTS: [(usize, usize, &str); 4] = [
    (0, 15, "Aug"),
    (17, 1, "Sept"),
    (47, 1, "Oct"),
    (78, 1, "Nov"),
];

/// The date of `day`, as `en-GB` writes a day and a short month: `9 Oct`.
/// A fixed day ends the 90 days, so the page reads the same on the server
/// and in the browser.
pub fn date_label_of(day: usize) -> String {
    let mut starts = MONTH_STARTS.iter().rev();
    let found = starts.find(|(first_day, _, _)| *first_day <= day);
    let Some((first_day, first_date, month)) = found else {
        return String::new();
    };
    let offset = day - first_day;
    let date = first_date + offset;
    format!("{date} {month}")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UpdateKind {
    Investigating,
    Identified,
    Monitoring,
    Resolved,
}

#[derive(Debug, PartialEq, Eq)]
pub struct IncidentUpdate {
    pub kind: UpdateKind,
    pub time: &'static str,
    pub text: &'static str,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Incident {
    pub title: &'static str,
    pub service_id: ServiceId,
    /// The day it happened, by its place in the last 90 days.
    pub day: usize,
    pub updates: &'static [IncidentUpdate],
}

/// The incident that unfolds in the demo, oldest update first.
pub static LIVE_INCIDENT: Incident = Incident {
    title: "Slow replies from Lumen",
    service_id: ServiceId::Models,
    day: TODAY,
    updates: &[
        IncidentUpdate {
            kind: UpdateKind::Investigating,
            time: "14:21",
            text: "Replies from Lumen take longer than usual. We are looking at the endpoint.",
        },
        IncidentUpdate {
            kind: UpdateKind::Identified,
            time: "14:29",
            text: "A capacity fault at the Lumen endpoint slows about a third of the requests.",
        },
        IncidentUpdate {
            kind: UpdateKind::Monitoring,
            time: "14:36",
            text: "New conversations now go to Lumen Swift. Replies are back under the target.",
        },
        IncidentUpdate {
            kind: UpdateKind::Resolved,
            time: "14:52",
            text: "Traffic moved to Lumen Swift while Lumen recovered. Lumen answers at its usual speed again.",
        },
    ],
};

pub static PAST_INCIDENTS: [Incident; 2] = [
    Incident {
        title: "Vector store answered slowly",
        service_id: ServiceId::Vectors,
        day: 74,
        updates: &[
            IncidentUpdate {
                kind: UpdateKind::Identified,
                time: "09:12",
                text: "A reindex of a large workspace took the search nodes over their memory limit.",
            },
            IncidentUpdate {
                kind: UpdateKind::Resolved,
                time: "09:45",
                text: "The reindex now runs in smaller batches. Searches were slow for 33 minutes.",
            },
        ],
    },
    Incident {
        title: "Tool gateway refused new connections",
        service_id: ServiceId::Tools,
        day: 55,
        updates: &[
            IncidentUpdate {
                kind: UpdateKind::Investigating,
                time: "17:03",
                text: "Agents cannot reach their tools. Runs wait instead of failing.",
            },
            IncidentUpdate {
                kind: UpdateKind::Resolved,
                time: "17:15",
                text: "An expired certificate was replaced. Waiting runs picked up where they stopped.",
            },
        ],
    },
];

pub const DEMO_EMAIL: &str = "mara@calderfreight.example";

/// A day read on the uptime bar of a service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    pub service_id: ServiceId,
    pub day: usize,
}

/// The day the demonstration reads on an uptime bar.
pub const DEMO_READING: Reading = Reading {
    service_id: ServiceId::Vectors,
    day: 74,
};

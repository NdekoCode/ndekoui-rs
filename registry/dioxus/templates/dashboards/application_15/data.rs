use std::sync::LazyLock;

use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::icons::{
    BotIcon, CalendarIcon, FilterIcon, HomeIcon, Icon, ListChecksIcon, NetworkIcon,
};
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use crate::components::lib::agent_run::SeriesSlot;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Brand {
    pub name: &'static str,
}

pub const BRAND: Brand = Brand {
    name: "Pebblecrest",
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Person {
    pub name: &'static str,
    pub role: &'static str,
}

pub const SALES_LEAD: Person = Person {
    name: "Nadine Mbuyi",
    role: "Sales lead",
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Agent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

const AGENT_SERIES: SeriesSlot = SeriesSlot::Two;

pub const AGENT: Agent = Agent {
    name: "Scout",
    series: AGENT_SERIES,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionId {
    Overview,
    Pipeline,
    Accounts,
    Tasks,
    Agent,
    Calendar,
}

impl SectionId {
    /// The section's `data-section`.
    pub fn value(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Pipeline => "pipeline",
            Self::Accounts => "accounts",
            Self::Tasks => "tasks",
            Self::Agent => "agent",
            Self::Calendar => "calendar",
        }
    }
}

pub struct NavItem {
    pub id: SectionId,
    pub label: &'static str,
    pub icon: Icon,
}

/// Sections live in a static list, so the same section is the same address.
impl PartialEq for NavItem {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

pub static NAV: [NavItem; 6] = [
    NavItem {
        id: SectionId::Overview,
        label: "Overview",
        icon: HomeIcon,
    },
    NavItem {
        id: SectionId::Accounts,
        label: "Accounts",
        icon: NetworkIcon,
    },
    NavItem {
        id: SectionId::Agent,
        label: "Agent",
        icon: BotIcon,
    },
    NavItem {
        id: SectionId::Pipeline,
        label: "Pipeline",
        icon: FilterIcon,
    },
    NavItem {
        id: SectionId::Tasks,
        label: "To do",
        icon: ListChecksIcon,
    },
    NavItem {
        id: SectionId::Calendar,
        label: "Next 14 days",
        icon: CalendarIcon,
    },
];

/// Which way a figure moved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Figure {
    pub label: &'static str,
    pub value: f64,
    pub format: NumberFormatOptions,
    pub suffix: Option<&'static str>,
    pub change: &'static str,
    pub direction: Direction,
}

const MONEY_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

pub static FIGURES: [Figure; 3] = [
    Figure {
        label: "Open deals",
        value: 42.0,
        format: NumberFormatOptions {
            maximum_fraction_digits: Some(0),
            ..NumberFormatOptions::new()
        },
        suffix: None,
        change: "6 more than last month",
        direction: Direction::Up,
    },
    Figure {
        label: "Won this month",
        value: 86400.0,
        format: MONEY_FORMAT,
        suffix: None,
        change: "up 12% on last month",
        direction: Direction::Up,
    },
    Figure {
        label: "Reply time",
        value: 3.4,
        format: NumberFormatOptions {
            minimum_fraction_digits: Some(1),
            maximum_fraction_digits: Some(1),
            ..NumberFormatOptions::new()
        },
        suffix: Some(" h"),
        change: "1.2 h faster than last month",
        direction: Direction::Down,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StageId {
    New,
    Qualified,
    Proposal,
    Negotiation,
    Won,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stage {
    pub id: StageId,
    pub label: &'static str,
}

pub const STAGES: [Stage; 5] = [
    Stage {
        id: StageId::New,
        label: "New",
    },
    Stage {
        id: StageId::Qualified,
        label: "Qualified",
    },
    Stage {
        id: StageId::Proposal,
        label: "Proposal",
    },
    Stage {
        id: StageId::Negotiation,
        label: "Negotiation",
    },
    Stage {
        id: StageId::Won,
        label: "Won",
    },
];

pub fn stage_label_of(id: StageId) -> &'static str {
    let stage = STAGES.iter().find(|candidate| candidate.id == id);
    let Some(stage) = stage else {
        return "";
    };
    stage.label
}

pub const STAGE_COUNTS_BEFORE: [u32; 5] = [128, 76, 41, 22, 11];

pub const STAGE_COUNTS_AFTER: [u32; 5] = [128, 92, 47, 24, 11];

pub const TREND_WEEKS: [&str; 12] = [
    "Aug 24", "Aug 31", "Sep 7", "Sep 14", "Sep 21", "Sep 28", "Oct 5", "Oct 12", "Oct 19",
    "Oct 26", "Nov 2", "Nov 9",
];

pub const NEW_LEADS: [u32; 12] = [38, 42, 40, 47, 52, 49, 55, 61, 58, 66, 71, 78];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Account {
    pub id: &'static str,
    pub name: &'static str,
    pub city: &'static str,
    pub stage: StageId,
    pub value_usd: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contact {
    pub id: &'static str,
    pub account_id: &'static str,
    pub name: &'static str,
    pub role: &'static str,
}

pub static ACCOUNTS: [Account; 6] = [
    Account {
        id: "copperline",
        name: "Copperline Logistics",
        city: "Lubumbashi",
        stage: StageId::Negotiation,
        value_usd: 48000.0,
    },
    Account {
        id: "highland",
        name: "Highland Roast Co",
        city: "Goma",
        stage: StageId::Proposal,
        value_usd: 22000.0,
    },
    Account {
        id: "riverbend",
        name: "Riverbend Fibre",
        city: "Kinshasa",
        stage: StageId::Won,
        value_usd: 64000.0,
    },
    Account {
        id: "sunmeadow",
        name: "Sunmeadow Solar",
        city: "Goma",
        stage: StageId::Qualified,
        value_usd: 35000.0,
    },
    Account {
        id: "northgate",
        name: "Northgate Foods",
        city: "Lyon",
        stage: StageId::Negotiation,
        value_usd: 41000.0,
    },
    Account {
        id: "stonebridge",
        name: "Stonebridge Clinics",
        city: "Kinshasa",
        stage: StageId::Proposal,
        value_usd: 18000.0,
    },
];

pub static CONTACTS: [Contact; 12] = [
    Contact {
        id: "esther",
        account_id: "copperline",
        name: "Esther Kasongo",
        role: "Operations director",
    },
    Contact {
        id: "didier",
        account_id: "copperline",
        name: "Didier Kalala",
        role: "Procurement lead",
    },
    Contact {
        id: "patrick",
        account_id: "highland",
        name: "Patrick Ilunga",
        role: "Founder",
    },
    Contact {
        id: "chantal",
        account_id: "highland",
        name: "Chantal Bahati",
        role: "Sales manager",
    },
    Contact {
        id: "grace",
        account_id: "riverbend",
        name: "Grace Mukendi",
        role: "Finance lead",
    },
    Contact {
        id: "jeanluc",
        account_id: "riverbend",
        name: "Jean-Luc Kabeya",
        role: "Head of IT",
    },
    Contact {
        id: "amani",
        account_id: "sunmeadow",
        name: "Amani Mwamba",
        role: "Project manager",
    },
    Contact {
        id: "lea",
        account_id: "sunmeadow",
        name: "Léa Safari",
        role: "Buyer",
    },
    Contact {
        id: "hugo",
        account_id: "northgate",
        name: "Hugo Lambert",
        role: "Supply chain lead",
    },
    Contact {
        id: "ines",
        account_id: "northgate",
        name: "Inès Moreau",
        role: "Quality manager",
    },
    Contact {
        id: "joel",
        account_id: "stonebridge",
        name: "Joël Banza",
        role: "Medical director",
    },
    Contact {
        id: "alphonsine",
        account_id: "stonebridge",
        name: "Alphonsine Tshimanga",
        role: "Administrator",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Account,
    Contact,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GraphNode {
    pub id: &'static str,
    pub kind: NodeKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GraphLink {
    pub account_id: &'static str,
    pub contact_id: &'static str,
}

pub fn contacts_of(account_id: &str) -> Vec<&'static Contact> {
    let members = CONTACTS
        .iter()
        .filter(|contact| contact.account_id == account_id);
    members.collect()
}

fn contact_node_of(contact: &Contact) -> GraphNode {
    GraphNode {
        id: contact.id,
        kind: NodeKind::Contact,
    }
}

fn nodes_of(account: &Account) -> Vec<GraphNode> {
    let account_node = GraphNode {
        id: account.id,
        kind: NodeKind::Account,
    };
    let mut nodes = vec![account_node];
    let contacts = contacts_of(account.id);
    let contact_nodes = contacts.into_iter().map(contact_node_of);
    nodes.extend(contact_nodes);
    nodes
}

fn graph_nodes_of() -> Vec<GraphNode> {
    let nodes = ACCOUNTS.iter().flat_map(nodes_of);
    nodes.collect()
}

fn link_of(contact: &Contact) -> GraphLink {
    GraphLink {
        account_id: contact.account_id,
        contact_id: contact.id,
    }
}

fn graph_links_of() -> Vec<GraphLink> {
    let links = CONTACTS.iter().map(link_of);
    links.collect()
}

/// Each account comes before its own contacts, which is the order the keyboard walks them in.
pub static GRAPH_NODES: LazyLock<Vec<GraphNode>> = LazyLock::new(graph_nodes_of);

pub static GRAPH_LINKS: LazyLock<Vec<GraphLink>> = LazyLock::new(graph_links_of);

pub fn account_of(id: &str) -> &'static Account {
    let found = ACCOUNTS.iter().find(|candidate| candidate.id == id);
    let Some(account) = found else {
        return &ACCOUNTS[0];
    };
    account
}

pub fn contact_of(id: &str) -> Option<&'static Contact> {
    CONTACTS.iter().find(|candidate| candidate.id == id)
}

pub fn format_money(value: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &MONEY_FORMAT);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeDetails {
    pub id: &'static str,
    pub title: &'static str,
    pub meta: String,
    pub spoken: String,
}

fn contact_details_of(contact: &'static Contact) -> NodeDetails {
    let account = account_of(contact.account_id);
    let meta = format!("{} at {}", contact.role, account.name);
    let spoken = format!("{}, {meta}", contact.name);
    NodeDetails {
        id: contact.id,
        title: contact.name,
        meta,
        spoken,
    }
}

pub fn details_of(id: &str) -> Option<NodeDetails> {
    let contact = contact_of(id);
    if let Some(contact) = contact {
        return Some(contact_details_of(contact));
    }
    let account = ACCOUNTS.iter().find(|candidate| candidate.id == id)?;
    let stage = stage_label_of(account.stage);
    let value = format_money(account.value_usd);
    let meta = format!("{} · {stage} · {value}", account.city);
    let spoken = format!("{}, {}, {stage}, {value}", account.name, account.city);
    let details = NodeDetails {
        id: account.id,
        title: account.name,
        meta,
        spoken,
    };
    Some(details)
}

pub fn spoken_node_of(id: &str) -> String {
    let details = details_of(id);
    let Some(details) = details else {
        return String::new();
    };
    details.spoken
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Task {
    pub id: &'static str,
    pub title: &'static str,
    pub due: &'static str,
}

pub static TASKS: [Task; 4] = [
    Task {
        id: "proposal",
        title: "Send the proposal to Copperline Logistics",
        due: "Today",
    },
    Task {
        id: "call",
        title: "Call Esther Kasongo about the renewal",
        due: "Today",
    },
    Task {
        id: "quotes",
        title: "Review quotes for Sunmeadow Solar",
        due: "Tomorrow",
    },
    Task {
        id: "goma",
        title: "Update the contacts in Goma",
        due: "Friday",
    },
];

pub static AGENT_TASK: Task = Task {
    id: "drafts",
    title: "Review the 3 follow-ups Scout drafted",
    due: "Today",
};

pub const DEMO_TASK: &str = "proposal";

pub fn task_of(id: &str) -> &'static Task {
    let mut known = TASKS.iter().chain(std::iter::once(&AGENT_TASK));
    let found = known.find(|candidate| candidate.id == id);
    let Some(task) = found else {
        return &TASKS[0];
    };
    task
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunId {
    Enrich,
    Qualify,
    Drafts,
    Merge,
}

impl RunId {
    /// The run's `data-run`.
    pub fn value(self) -> &'static str {
        match self {
            Self::Enrich => "enrich",
            Self::Qualify => "qualify",
            Self::Drafts => "drafts",
            Self::Merge => "merge",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunStatus {
    Queued,
    Running,
    Waiting,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunSeed {
    pub id: RunId,
    pub title: &'static str,
    pub status: RunStatus,
    pub note: &'static str,
    pub request: Option<&'static str>,
}

pub static RUNS: [RunSeed; 4] = [
    RunSeed {
        id: RunId::Merge,
        title: "Merge duplicate accounts",
        status: RunStatus::Waiting,
        note: "",
        request: Some("Merge 3 duplicate accounts into 3 records"),
    },
    RunSeed {
        id: RunId::Qualify,
        title: "Qualify new leads",
        status: RunStatus::Running,
        note: "Scoring 128 leads against your rules",
        request: None,
    },
    RunSeed {
        id: RunId::Drafts,
        title: "Draft follow-ups for stalled deals",
        status: RunStatus::Queued,
        note: "",
        request: None,
    },
    RunSeed {
        id: RunId::Enrich,
        title: "Enrich 24 new leads",
        status: RunStatus::Done,
        note: "Added company size and city to 24 leads",
        request: None,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunCopy {
    pub running: &'static str,
    pub done: &'static str,
}

/// What a run says while it works and once it is done, as `RUN_COPY[id]`.
pub fn run_copy_of(id: RunId) -> RunCopy {
    match id {
        RunId::Enrich => RunCopy {
            running: "Adding company size and city",
            done: "Added company size and city to 24 leads",
        },
        RunId::Qualify => RunCopy {
            running: "Scoring 128 leads against your rules",
            done: "Moved 16 leads to Qualified",
        },
        RunId::Drafts => RunCopy {
            running: "Writing 3 follow-ups",
            done: "3 drafts are ready for your review",
        },
        RunId::Merge => RunCopy {
            running: "Merging 3 duplicate accounts",
            done: "Allowed by you. 3 duplicates merged",
        },
    }
}

pub const DENIED_NOTE: &str = "Denied by you. Nothing was merged";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventKind {
    Call,
    Demo,
    Deadline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DayEvent {
    pub id: &'static str,
    pub day_index: usize,
    pub kind: EventKind,
    pub title: &'static str,
    pub time: &'static str,
}

/// The strip starts on a fixed day, so the server and the browser draw the same dates.
pub const STRIP_START: &str = "2026-11-13";

pub const STRIP_DAYS: usize = 14;

pub static EVENTS: [DayEvent; 8] = [
    DayEvent {
        id: "proposal-due",
        day_index: 0,
        kind: EventKind::Deadline,
        title: "Proposal due, Copperline Logistics",
        time: "17:00",
    },
    DayEvent {
        id: "call-esther",
        day_index: 0,
        kind: EventKind::Call,
        title: "Call with Esther Kasongo",
        time: "15:00",
    },
    DayEvent {
        id: "demo-highland",
        day_index: 3,
        kind: EventKind::Demo,
        title: "Demo for Highland Roast Co",
        time: "10:00",
    },
    DayEvent {
        id: "renewal-riverbend",
        day_index: 4,
        kind: EventKind::Call,
        title: "Renewal call with Riverbend Fibre",
        time: "11:30",
    },
    DayEvent {
        id: "quotes-sunmeadow",
        day_index: 6,
        kind: EventKind::Deadline,
        title: "Quotes due, Sunmeadow Solar",
        time: "12:00",
    },
    DayEvent {
        id: "demo-stonebridge",
        day_index: 6,
        kind: EventKind::Demo,
        title: "Demo for Stonebridge Clinics",
        time: "14:00",
    },
    DayEvent {
        id: "sign-copperline",
        day_index: 10,
        kind: EventKind::Deadline,
        title: "Contract signing, Copperline Logistics",
        time: "09:30",
    },
    DayEvent {
        id: "checkin-northgate",
        day_index: 12,
        kind: EventKind::Call,
        title: "Check-in with Northgate Foods",
        time: "16:00",
    },
];

/// The word of an event kind, as `KIND_WORD[kind]`.
pub fn kind_word_of(kind: EventKind) -> &'static str {
    match kind {
        EventKind::Call => "Call",
        EventKind::Demo => "Demo",
        EventKind::Deadline => "Deadline",
    }
}

pub fn events_of_day(day_index: usize) -> Vec<&'static DayEvent> {
    let events = EVENTS.iter().filter(|event| event.day_index == day_index);
    events.collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StripDay {
    pub index: usize,
    pub weekday: &'static str,
    pub day_of_month: u32,
    pub spoken: String,
}

/// `{ weekday: 'short' }` in `en-US`, Sunday first.
const SHORT_WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

/// `{ weekday: 'long' }` in `en-US`, Sunday first.
const LONG_WEEKDAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

/// `{ month: 'long' }` in `en-US`, January first.
const LONG_MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// `{ weekday: 'long', day: 'numeric', month: 'long' }` in `en-US`: `Friday, November 13`.
fn spoken_day_of(date: CalendarDate) -> String {
    let weekday_index = date.weekday() as usize;
    let weekday = LONG_WEEKDAYS[weekday_index];
    let month_index = date.month() as usize - 1;
    let month = LONG_MONTHS[month_index];
    let day = date.day();
    format!("{weekday}, {month} {day}")
}

fn strip_day_of(start: CalendarDate, index: usize) -> StripDay {
    let offset = index as i64;
    let date = start.add_days(offset);
    let weekday_index = date.weekday() as usize;
    StripDay {
        index,
        weekday: SHORT_WEEKDAYS[weekday_index],
        day_of_month: date.day(),
        spoken: spoken_day_of(date),
    }
}

fn strip_of() -> Vec<StripDay> {
    let parsed = CalendarDate::parse_iso(STRIP_START);
    let Some(start) = parsed else {
        return Vec::new();
    };
    let days = (0..STRIP_DAYS).map(|index| strip_day_of(start, index));
    days.collect()
}

pub static STRIP: LazyLock<Vec<StripDay>> = LazyLock::new(strip_of);

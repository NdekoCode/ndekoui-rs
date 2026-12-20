#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanId {
    Starter,
    Team,
    Business,
    Enterprise,
}

impl PlanId {
    pub fn label(self) -> &'static str {
        match self {
            Self::Starter => "Starter",
            Self::Team => "Team",
            Self::Business => "Business",
            Self::Enterprise => "Enterprise",
        }
    }

    /// Plans sort by size, not by letter.
    pub fn rank(self) -> u8 {
        match self {
            Self::Starter => 0,
            Self::Team => 1,
            Self::Business => 2,
            Self::Enterprise => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionId {
    Europe,
    NorthAmerica,
    AsiaPacific,
    LatinAmerica,
}

impl RegionId {
    pub fn label(self) -> &'static str {
        match self {
            Self::Europe => "Europe",
            Self::NorthAmerica => "North America",
            Self::AsiaPacific => "Asia Pacific",
            Self::LatinAmerica => "Latin America",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Health {
    Healthy,
    Watch,
    Risk,
}

impl Health {
    pub fn label(self) -> &'static str {
        match self {
            Self::Healthy => "Healthy",
            Self::Watch => "Watch",
            Self::Risk => "At risk",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnerId {
    Maya,
    Jonas,
    Priya,
    Tomas,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Owner {
    pub id: OwnerId,
    /// What the attributes and the demonstration's presses call the owner.
    pub key: &'static str,
    pub name: &'static str,
    pub first_name: &'static str,
}

pub static OWNERS: [Owner; 4] = [
    Owner {
        id: OwnerId::Maya,
        key: "maya",
        name: "Maya Okafor",
        first_name: "Maya",
    },
    Owner {
        id: OwnerId::Jonas,
        key: "jonas",
        name: "Jonas Weber",
        first_name: "Jonas",
    },
    Owner {
        id: OwnerId::Priya,
        key: "priya",
        name: "Priya Nair",
        first_name: "Priya",
    },
    Owner {
        id: OwnerId::Tomas,
        key: "tomas",
        name: "Tomas Rivera",
        first_name: "Tomas",
    },
];

pub fn owner_of(id: OwnerId) -> &'static Owner {
    let found = OWNERS.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&OWNERS[0])
}

pub const PLANS: [PlanId; 4] = [
    PlanId::Starter,
    PlanId::Team,
    PlanId::Business,
    PlanId::Enterprise,
];

pub const REGIONS: [RegionId; 4] = [
    RegionId::Europe,
    RegionId::NorthAmerica,
    RegionId::AsiaPacific,
    RegionId::LatinAmerica,
];

#[derive(Debug, PartialEq, Eq)]
pub struct Account {
    pub id: &'static str,
    pub name: &'static str,
    pub plan: PlanId,
    pub region: RegionId,
    pub seats: u32,
    /// Seats added or removed since last quarter.
    pub seats_delta: i32,
    /// The day the contract renews, as an ISO day.
    pub renewal: &'static str,
    pub health: Health,
    pub owner: OwnerId,
    /// What the account team noticed last, as one plain fact.
    pub signal: &'static str,
}

/// The day the sample data is read on. A fixed day keeps the server and the
/// browser on the same page.
const TODAY: &str = "2026-11-12";

const QUARTER_END: &str = "2026-12-31";

const THIS_YEAR: &str = "2026";

pub const TODAY_LABEL: &str = "Nov 12";

/// Invented companies, seats and dates. The figures are illustrative.
pub static ACCOUNTS: [Account; 24] = [
    Account {
        id: "halden-works",
        name: "Halden Works",
        plan: PlanId::Enterprise,
        region: RegionId::Europe,
        seats: 320,
        seats_delta: 24,
        renewal: "2026-12-04",
        health: Health::Healthy,
        owner: OwnerId::Maya,
        signal: "Their admin asked about audit logs in October",
    },
    Account {
        id: "norhaven-freight",
        name: "Norhaven Freight",
        plan: PlanId::Business,
        region: RegionId::NorthAmerica,
        seats: 84,
        seats_delta: -6,
        renewal: "2027-03-18",
        health: Health::Watch,
        owner: OwnerId::Jonas,
        signal: "Usage dropped after two dispatchers left in September",
    },
    Account {
        id: "solway-books",
        name: "Solway Books",
        plan: PlanId::Team,
        region: RegionId::Europe,
        seats: 26,
        seats_delta: 3,
        renewal: "2026-11-30",
        health: Health::Healthy,
        owner: OwnerId::Priya,
        signal: "They opened one ticket this quarter, solved the same day",
    },
    Account {
        id: "kestrel-labs",
        name: "Kestrel Labs",
        plan: PlanId::Enterprise,
        region: RegionId::Europe,
        seats: 140,
        seats_delta: -18,
        renewal: "2027-02-09",
        health: Health::Risk,
        owner: OwnerId::Maya,
        signal: "Weekly logins fell by a third since their reorganisation",
    },
    Account {
        id: "marlow-finch",
        name: "Marlow & Finch",
        plan: PlanId::Starter,
        region: RegionId::Europe,
        seats: 8,
        seats_delta: 0,
        renewal: "2027-05-21",
        health: Health::Healthy,
        owner: OwnerId::Tomas,
        signal: "They are still on the first project they created",
    },
    Account {
        id: "brightwell-health",
        name: "Brightwell Health",
        plan: PlanId::Enterprise,
        region: RegionId::NorthAmerica,
        seats: 410,
        seats_delta: 40,
        renewal: "2026-12-15",
        health: Health::Watch,
        owner: OwnerId::Jonas,
        signal: "A second department is waiting on a security review",
    },
    Account {
        id: "pallas-robotics",
        name: "Pallas Robotics",
        plan: PlanId::Business,
        region: RegionId::AsiaPacific,
        seats: 96,
        seats_delta: 12,
        renewal: "2027-01-27",
        health: Health::Healthy,
        owner: OwnerId::Priya,
        signal: "Their team built nine automations last month",
    },
    Account {
        id: "verano-foods",
        name: "Verano Foods",
        plan: PlanId::Team,
        region: RegionId::LatinAmerica,
        seats: 34,
        seats_delta: -9,
        renewal: "2026-12-22",
        health: Health::Risk,
        owner: OwnerId::Tomas,
        signal: "Two invoices were paid late this year",
    },
    Account {
        id: "tidemark-energy",
        name: "Tidemark Energy",
        plan: PlanId::Enterprise,
        region: RegionId::Europe,
        seats: 88,
        seats_delta: 4,
        renewal: "2027-04-02",
        health: Health::Healthy,
        owner: OwnerId::Maya,
        signal: "They asked for a quote on 40 more seats",
    },
    Account {
        id: "quillon-legal",
        name: "Quillon Legal",
        plan: PlanId::Business,
        region: RegionId::Europe,
        seats: 62,
        seats_delta: -11,
        renewal: "2026-11-19",
        health: Health::Risk,
        owner: OwnerId::Priya,
        signal: "Their champion moved to another firm in August",
    },
    Account {
        id: "aster-studio",
        name: "Aster Studio",
        plan: PlanId::Starter,
        region: RegionId::NorthAmerica,
        seats: 5,
        seats_delta: 0,
        renewal: "2027-06-11",
        health: Health::Healthy,
        owner: OwnerId::Jonas,
        signal: "Both founders log in every day",
    },
    Account {
        id: "lumiere-travel",
        name: "Lumiere Travel",
        plan: PlanId::Team,
        region: RegionId::Europe,
        seats: 41,
        seats_delta: -4,
        renewal: "2027-01-14",
        health: Health::Watch,
        owner: OwnerId::Maya,
        signal: "Seasonal staff left and their seats were not removed",
    },
    Account {
        id: "corvid-security",
        name: "Corvid Security",
        plan: PlanId::Enterprise,
        region: RegionId::AsiaPacific,
        seats: 230,
        seats_delta: 30,
        renewal: "2027-03-05",
        health: Health::Healthy,
        owner: OwnerId::Priya,
        signal: "They rolled out to their Sydney office this quarter",
    },
    Account {
        id: "fennel-market",
        name: "Fennel Market",
        plan: PlanId::Starter,
        region: RegionId::LatinAmerica,
        seats: 12,
        seats_delta: 2,
        renewal: "2027-02-24",
        health: Health::Watch,
        owner: OwnerId::Tomas,
        signal: "The owner has not logged in for three weeks",
    },
    Account {
        id: "greyfriars-bank",
        name: "Greyfriars Bank",
        plan: PlanId::Enterprise,
        region: RegionId::Europe,
        seats: 540,
        seats_delta: -35,
        renewal: "2026-12-11",
        health: Health::Risk,
        owner: OwnerId::Maya,
        signal: "Their procurement team asked for the contract terms twice",
    },
    Account {
        id: "ironbridge-tools",
        name: "Ironbridge Tools",
        plan: PlanId::Business,
        region: RegionId::NorthAmerica,
        seats: 118,
        seats_delta: 9,
        renewal: "2027-05-08",
        health: Health::Healthy,
        owner: OwnerId::Jonas,
        signal: "They renewed a month early last year",
    },
    Account {
        id: "rowan-clinics",
        name: "Rowan Clinics",
        plan: PlanId::Team,
        region: RegionId::AsiaPacific,
        seats: 29,
        seats_delta: 5,
        renewal: "2026-12-29",
        health: Health::Healthy,
        owner: OwnerId::Priya,
        signal: "Three clinics were added since spring",
    },
    Account {
        id: "larkspur-media",
        name: "Larkspur Media",
        plan: PlanId::Business,
        region: RegionId::Europe,
        seats: 73,
        seats_delta: 7,
        renewal: "2027-04-19",
        health: Health::Healthy,
        owner: OwnerId::Tomas,
        signal: "Editors use it daily, the sales team barely at all",
    },
    Account {
        id: "heron-logistics",
        name: "Heron Logistics",
        plan: PlanId::Enterprise,
        region: RegionId::LatinAmerica,
        seats: 164,
        seats_delta: -14,
        renewal: "2027-01-06",
        health: Health::Watch,
        owner: OwnerId::Tomas,
        signal: "Another vendor ran a pilot with their operations team",
    },
    Account {
        id: "pemberton-schools",
        name: "Pemberton Schools",
        plan: PlanId::Team,
        region: RegionId::NorthAmerica,
        seats: 48,
        seats_delta: 6,
        renewal: "2027-03-29",
        health: Health::Healthy,
        owner: OwnerId::Jonas,
        signal: "Usage follows the school calendar and is back up",
    },
    Account {
        id: "rookery-games",
        name: "Rookery Games",
        plan: PlanId::Starter,
        region: RegionId::AsiaPacific,
        seats: 9,
        seats_delta: -3,
        renewal: "2026-11-25",
        health: Health::Risk,
        owner: OwnerId::Priya,
        signal: "The card on file expired in October",
    },
    Account {
        id: "saltmarsh-hotels",
        name: "Saltmarsh Hotels",
        plan: PlanId::Business,
        region: RegionId::Europe,
        seats: 104,
        seats_delta: 10,
        renewal: "2027-06-02",
        health: Health::Watch,
        owner: OwnerId::Maya,
        signal: "They asked how to add a second workspace",
    },
    Account {
        id: "thornbury-insurance",
        name: "Thornbury Insurance",
        plan: PlanId::Enterprise,
        region: RegionId::Europe,
        seats: 275,
        seats_delta: 21,
        renewal: "2027-02-17",
        health: Health::Healthy,
        owner: OwnerId::Jonas,
        signal: "Their compliance team signed off on the data policy",
    },
    Account {
        id: "wexford-dairy",
        name: "Wexford Dairy",
        plan: PlanId::Team,
        region: RegionId::Europe,
        seats: 22,
        seats_delta: 1,
        renewal: "2027-04-27",
        health: Health::Healthy,
        owner: OwnerId::Priya,
        signal: "One person does all the work in it",
    },
];

pub fn account_of(id: &str) -> &'static Account {
    let found = ACCOUNTS.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&ACCOUNTS[0])
}

/// A renewal still to come before the quarter ends. ISO days compare as
/// text.
pub fn renews_this_quarter(account: &Account) -> bool {
    let is_still_ahead = account.renewal >= TODAY;
    let is_before_quarter_end = account.renewal <= QUARTER_END;
    is_still_ahead && is_before_quarter_end
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn month_label_of(month: &str) -> &'static str {
    let number = month.parse::<usize>().unwrap_or(1);
    let index = number.saturating_sub(1);
    let found = MONTHS.get(index);
    found.copied().unwrap_or(MONTHS[0])
}

/// Dec 4 this year, Mar 18, 2027 after it, in a fixed time zone so a day
/// never shifts between the server and the browser.
pub fn renewal_label_of(renewal: &str) -> String {
    let mut parts = renewal.split('-');
    let year = parts.next().unwrap_or_default();
    let month = parts.next().unwrap_or_default();
    let day = parts.next().unwrap_or_default();
    let month_label = month_label_of(month);
    let day_number = day.parse::<u32>().unwrap_or(1);
    let is_this_year = year == THIS_YEAR;
    if is_this_year {
        return format!("{month_label} {day_number}");
    }
    format!("{month_label} {day_number}, {year}")
}

fn seats_change_of(delta: i32) -> String {
    if delta > 0 {
        return format!("{delta} more than last quarter");
    }
    if delta < 0 {
        let fewer = delta.unsigned_abs();
        return format!("{fewer} fewer than last quarter");
    }
    String::from("the same as last quarter")
}

fn next_step_of(account: &Account) -> String {
    let day = renewal_label_of(account.renewal);
    let is_soon = renews_this_quarter(account);
    let is_at_risk = account.health == Health::Risk;
    let is_urgent = is_at_risk && is_soon;
    if is_urgent {
        return format!("It renews on {day}: call them before then.");
    }
    if is_at_risk {
        return format!("Worth a call well before it renews on {day}.");
    }
    if account.health == Health::Watch {
        return format!("Keep an eye on it until it renews on {day}.");
    }
    if is_soon {
        return format!("It renews on {day}, a good moment to offer the yearly plan.");
    }
    format!("Nothing to do before it renews on {day}.")
}

/// Three sentences written from the fields of the row. No model is called.
pub fn summary_of(account: &Account) -> String {
    let plan = account.plan.label();
    let change = seats_change_of(account.seats_delta);
    let facts = format!(
        "{} is on {plan} with {} seats, {change}.",
        account.name, account.seats
    );
    let next_step = next_step_of(account);
    format!("{facts} {}. {next_step}", account.signal)
}

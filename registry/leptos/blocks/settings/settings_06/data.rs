#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LicenseId {
    Desktop,
    Server,
}

impl LicenseId {
    /// The license's name in data attributes and press keys.
    pub fn value(self) -> &'static str {
        match self {
            Self::Desktop => "desktop",
            Self::Server => "server",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LicenseStatus {
    Active,
    Expiring,
}

/// A word for one, and for many.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Words {
    pub one: &'static str,
    pub many: &'static str,
}

/// How many groups a key has.
pub const GROUP_COUNT: usize = 5;

#[derive(Clone, Copy, PartialEq)]
pub struct License {
    pub id: LicenseId,
    pub product: &'static str,
    pub plan: &'static str,
    /// The key in groups of four, as it is printed and typed.
    pub groups: [&'static str; GROUP_COUNT],
    pub issued_on: &'static str,
    /// Renews on, or expires on: what happens at the end of the term.
    pub term_line: &'static str,
    pub status: LicenseStatus,
    pub status_label: &'static str,
    /// What one place in the license is called, and what takes it.
    pub unit: Words,
    pub meter_label: &'static str,
    pub holders: Words,
    pub used: u32,
    pub limit: u32,
}

pub const WORKSPACE_NAME: &str = "Tidewell Studio";

/// A share of places in use from which the meter turns to the warning pair.
pub const NEAR_LIMIT_SHARE: f64 = 0.8;

const NEXT_DESKTOP_KEYS: [[&str; GROUP_COUNT]; 2] = [
    ["TWD", "8PLA", "DEMO", "W3NC", "5VJE"],
    ["TWD", "R2KX", "DEMO", "H7QB", "9MTF"],
];

const NEXT_SERVER_KEYS: [[&str; GROUP_COUNT]; 2] = [
    ["TWS", "J4ZE", "DEMO", "C8LU", "2PXR"],
    ["TWS", "N6WD", "DEMO", "K3YA", "7GHS"],
];

/// Sample keys, each with the word DEMO in it: they unlock nothing. A regenerated key takes the
/// next one of its product.
pub fn next_keys_of(id: LicenseId) -> &'static [[&'static str; GROUP_COUNT]] {
    match id {
        LicenseId::Desktop => &NEXT_DESKTOP_KEYS,
        LicenseId::Server => &NEXT_SERVER_KEYS,
    }
}

pub const LICENSES: [License; 2] = [
    License {
        id: LicenseId::Desktop,
        product: "Tidewell Desktop",
        plan: "Team license, 25 seats",
        groups: ["TWD", "4K7Q", "DEMO", "2XM9", "TW8R"],
        issued_on: "Mar 3, 2026",
        term_line: "Renews Mar 3, 2027",
        status: LicenseStatus::Active,
        status_label: "Active",
        unit: Words {
            one: "seat",
            many: "seats",
        },
        meter_label: "Seats in use",
        holders: Words {
            one: "computer",
            many: "computers",
        },
        used: 18,
        limit: 25,
    },
    License {
        id: LicenseId::Server,
        product: "Tidewell Server",
        plan: "Self-hosted, 4 nodes",
        groups: ["TWS", "9BHT", "DEMO", "6QNV", "K4DW"],
        issued_on: "Dec 1, 2025",
        term_line: "Expires Dec 1, 2026",
        status: LicenseStatus::Expiring,
        status_label: "Expires in 19 days",
        unit: Words {
            one: "node",
            many: "nodes",
        },
        meter_label: "Nodes in use",
        holders: Words {
            one: "server",
            many: "servers",
        },
        used: 4,
        limit: 4,
    },
];

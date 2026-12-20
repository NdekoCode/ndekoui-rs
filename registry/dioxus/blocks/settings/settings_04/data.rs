#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Environment {
    Live,
    Test,
}

impl Environment {
    /// The word a key's secret starts with, and the value of its segment.
    pub fn value(self) -> &'static str {
        match self {
            Self::Live => "live",
            Self::Test => "test",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Live => "Live",
            Self::Test => "Test",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Read,
    Full,
}

impl Access {
    /// The value of the access's segment.
    pub fn value(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Full => "full",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Read => "Read only",
            Self::Full => "Full access",
        }
    }

    pub fn scopes(self) -> &'static [&'static str] {
        match self {
            Self::Read => &["projects.read", "time.read", "reports.read"],
            Self::Full => &[
                "projects.write",
                "time.write",
                "reports.read",
                "invoices.read",
            ],
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct ApiKey {
    pub id: String,
    pub name: String,
    pub environment: Environment,
    /// The last characters of the secret: all a row ever shows of it.
    pub tail: &'static str,
    pub created_on: &'static str,
    pub created_by: &'static str,
    pub last_used: &'static str,
    /// Days since the last request, once a key has gone quiet long enough to be flagged.
    pub idle_days: Option<u32>,
    /// Spend this month, in cents.
    pub spend_cents: u32,
    pub access: Access,
    /// Requests on each of the last 14 days, oldest first.
    pub requests: [u32; 14],
}

pub const WORKSPACE_NAME: &str = "Tidewell Studio";

pub const YOU: &str = "Dana Whitfield";

pub const TODAY: &str = "Nov 12, 2026";

/// A key that has not called the API for this long is flagged as idle.
pub const IDLE_AFTER_DAYS: u32 = 30;

pub const NAME_MAX_LENGTH: u32 = 40;

/// Sample secrets, shown once when a key is made. They open nothing: the word "example" in each
/// says so to anyone who copies one.
pub const SAMPLE_SECRETS: [&str; 4] = [
    "example8fM3sQ1vX6nB",
    "example2Hc9Lp5Rz7Ka",
    "example6Tn4Wd8Ye3Gs",
    "example9Jb7Fx2Mq5Ur",
];

pub fn keys() -> Vec<ApiKey> {
    vec![
        ApiKey {
            id: "production".to_string(),
            name: "Production server".to_string(),
            environment: Environment::Live,
            tail: "Q7xk",
            created_on: "Mar 4, 2026",
            created_by: "Amara Okafor",
            last_used: "2 min ago",
            idle_days: None,
            spend_cents: 18420,
            access: Access::Full,
            requests: [
                1180, 1240, 960, 1310, 1420, 890, 770, 1260, 1390, 1450, 1330, 980, 860, 1210,
            ],
        },
        ApiKey {
            id: "billing-worker".to_string(),
            name: "Billing worker".to_string(),
            environment: Environment::Live,
            tail: "m3Rd",
            created_on: "Jan 12, 2026",
            created_by: "Lucas Moreau",
            last_used: "1 hour ago",
            idle_days: None,
            spend_cents: 4175,
            access: Access::Read,
            requests: [
                210, 190, 240, 260, 180, 90, 70, 230, 250, 270, 220, 110, 80, 240,
            ],
        },
        ApiKey {
            id: "staging".to_string(),
            name: "Staging".to_string(),
            environment: Environment::Test,
            tail: "v8Wn",
            created_on: "Feb 2, 2026",
            created_by: "Priya Raman",
            last_used: "today",
            idle_days: None,
            spend_cents: 0,
            access: Access::Full,
            requests: [40, 65, 30, 80, 55, 0, 0, 70, 90, 45, 60, 0, 10, 85],
        },
        ApiKey {
            id: "old-import".to_string(),
            name: "Old import script".to_string(),
            environment: Environment::Live,
            tail: "b2Tf",
            created_on: "Aug 19, 2025",
            created_by: "Mateo Silva",
            last_used: "Oct 1",
            idle_days: Some(42),
            spend_cents: 0,
            access: Access::Full,
            requests: [0; 14],
        },
    ]
}

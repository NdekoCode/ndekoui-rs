pub const PRODUCT_NAME: &str = "Greywater";

pub const CHECK_MS: u64 = 900;

pub const HANDOFF_MS: u64 = 2400;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Works,
    NotSetUp,
    Refused,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Company {
    pub domain: &'static str,
    pub name: &'static str,
    pub line: &'static str,
    pub outcome: Outcome,
}

pub static COMPANIES: [Company; 3] = [
    Company {
        domain: "harbourline.example",
        name: "Harbourline",
        line: "Signs you in",
        outcome: Outcome::Works,
    },
    Company {
        domain: "openfield.example",
        name: "Openfield",
        line: "Not set up yet",
        outcome: Outcome::NotSetUp,
    },
    Company {
        domain: "northgate.example",
        name: "Northgate",
        line: "Refuses the account",
        outcome: Outcome::Refused,
    },
];

pub const IDENTITY_NAME: &str = "Keystone ID";

pub fn domain_of(text: &str) -> String {
    let lowered = text.trim().to_lowercase();
    let after_at = lowered.rsplit('@').next();
    after_at.unwrap_or_default().to_string()
}

pub fn company_of(domain: &str) -> Option<&'static Company> {
    COMPANIES.iter().find(|company| company.domain == domain)
}

pub fn domain_problem_of(text: &str) -> Option<String> {
    let domain = domain_of(text);
    if domain.is_empty() {
        return Some("Enter your work email or company domain".to_string());
    }
    let has_dot = domain.contains('.');
    if !has_dot {
        return Some("Enter a full domain, like company.com".to_string());
    }
    let is_known = company_of(&domain).is_some();
    if !is_known {
        return Some("We do not know this domain. Check the spelling".to_string());
    }
    None
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Domain,
    HandOff,
    SignedIn,
    NotSetUp,
    Refused,
}

impl Step {
    pub fn key(self) -> &'static str {
        match self {
            Self::Domain => "domain",
            Self::HandOff => "hand-off",
            Self::SignedIn => "signed-in",
            Self::NotSetUp => "not-set-up",
            Self::Refused => "refused",
        }
    }
}

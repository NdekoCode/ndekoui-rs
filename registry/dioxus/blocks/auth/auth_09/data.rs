pub const PRODUCT_NAME: &str = "Harrowgate";

pub const CREATE_MS: u64 = 1200;

pub const HEADLINE_LIMIT: usize = 60;

pub const DONE: usize = 4;

pub const STEP_COUNT: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct StepInfo {
    pub key: &'static str,
    pub name: &'static str,
    pub title: &'static str,
    pub line: &'static str,
}

pub static STEPS: [StepInfo; STEP_COUNT] = [
    StepInfo {
        key: "account",
        name: "Account",
        title: "Start with an account",
        line: "You sign in with these later.",
    },
    StepInfo {
        key: "profile",
        name: "Profile",
        title: "How should we introduce you?",
        line: "Members see this on everything you share.",
    },
    StepInfo {
        key: "topics",
        name: "Topics",
        title: "What do you like to make?",
        line: "Pick up to three. They shape your first feed.",
    },
    StepInfo {
        key: "review",
        name: "Review",
        title: "Does this look right?",
        line: "Nothing is public until you create the account.",
    },
];

pub const TOPIC_LIMIT: usize = 3;

pub const TOPICS: [&str; 9] = [
    "Pottery",
    "Bookbinding",
    "Weaving",
    "Woodwork",
    "Letterpress",
    "Dyeing",
    "Basketry",
    "Glass",
    "Paper",
];

pub fn position_of(step: usize) -> usize {
    step.min(STEP_COUNT)
}

pub fn handle_of(name: &str) -> String {
    let lowered = name.to_lowercase();
    let kept = lowered
        .chars()
        .filter(|character| character.is_ascii_alphanumeric());
    kept.collect()
}

pub fn headline_problem_of(headline: &str) -> Option<String> {
    let length = headline.chars().count();
    if length <= HEADLINE_LIMIT {
        return None;
    }
    Some(format!("Keep it under {HEADLINE_LIMIT} characters"))
}

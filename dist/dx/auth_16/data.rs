pub const PRODUCT_NAME: &str = "Larkfield";

pub const PERSON: &str = "Ines Hallorand";

pub const LINK_PAGE: &str = "larkfield.example/tv";

pub const CODE_SECONDS: u32 = 90;

pub const APPROVE_MS: u64 = 900;

const CODES: [&str; 4] = ["FERN-2741", "MOSS-6308", "REED-9152", "DUNE-4076"];

pub const FILMS: [(&str, &str); 4] = [
    (
        "The Long Orchard",
        "color-mix(in oklab, var(--series-1) 82%, black)",
    ),
    (
        "Salt Road",
        "color-mix(in oklab, var(--series-2) 82%, black)",
    ),
    (
        "Night Ferry",
        "color-mix(in oklab, var(--series-3) 82%, black)",
    ),
    (
        "A Field Guide",
        "color-mix(in oklab, var(--series-4) 82%, black)",
    ),
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Waiting,
    Expired,
    Denied,
    SignedIn,
}

impl Screen {
    pub fn key(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Expired => "expired",
            Self::Denied => "denied",
            Self::SignedIn => "signed-in",
        }
    }
}

pub fn code_at(turn: usize) -> &'static str {
    let index = turn % CODES.len();
    CODES[index]
}

pub fn cleaned_code(text: &str) -> String {
    let kept: String = text.chars().filter(char::is_ascii_alphanumeric).collect();
    kept.to_uppercase()
}

pub fn code_problem_of(typed: &str, turn: usize, screen: Screen) -> Option<String> {
    let cleaned = cleaned_code(typed);
    if cleaned.is_empty() {
        return Some("Enter the code from your television".to_string());
    }
    let is_current = cleaned == cleaned_code(code_at(turn));
    let is_live = screen == Screen::Waiting;
    if is_current && is_live {
        return None;
    }
    let is_old = CODES.iter().any(|code| cleaned_code(code) == cleaned);
    if is_old {
        return Some("That code has expired. Use the one on screen now".to_string());
    }
    Some("No television shows this code. Check the letters".to_string())
}

pub const PRODUCT_NAME: &str = "Fernhollow";

pub const ADDRESS_HOST: &str = "fernhollow.example";

pub const CREATE_MS: u64 = 1400;

pub const TEAM_TYPES: [&str; 4] = ["Design", "Engineering", "Events", "Research"];

pub const FALLBACK_WORKSPACE: &str = "Your workspace";

pub const FALLBACK_PERSON: &str = "You";

pub fn projects_of(team: &str) -> [&'static str; 3] {
    match team {
        "Engineering" => ["Release checklist", "Bug triage", "On-call notes"],
        "Events" => ["Venue shortlist", "Guest list", "Run of the day"],
        "Research" => ["Interview notes", "Open questions", "Reading list"],
        _ => ["Brand refresh", "Icon requests", "Design reviews"],
    }
}

pub fn shown_or(text: &str, fallback: &str) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return fallback.to_string();
    }
    trimmed.to_string()
}

pub fn initial_of(name: &str) -> String {
    let first = name.chars().next();
    let Some(first) = first else {
        return String::new();
    };
    first.to_uppercase().collect()
}

pub const PRODUCT_NAME: &str = "Rookhaven";

pub const ADDRESS_HOST: &str = "rookhaven.example";

pub const SAVE_MS: u64 = 1000;

pub const SIZES: [&str; 5] = ["Just me", "2 to 10", "11 to 50", "51 to 200", "Over 200"];

pub const INDUSTRIES: [&str; 6] = [
    "Building and repairs",
    "Education",
    "Farming and food",
    "Health",
    "Software",
    "Something else",
];

const TAKEN_ADDRESSES: [&str; 3] = ["tidewater", "marlow", "rookhaven"];

pub fn is_taken(address: &str) -> bool {
    TAKEN_ADDRESSES.contains(&address)
}

pub fn suggestion_of(address: &str) -> String {
    format!("{address}-hq")
}

pub fn initial_of(name: &str) -> String {
    let first = name.trim().chars().next();
    let Some(first) = first else {
        return "O".to_string();
    };
    first.to_uppercase().collect()
}

pub fn address_problem_of(address: &str) -> Option<String> {
    if address.is_empty() {
        return Some("Choose an address".to_string());
    }
    if is_taken(address) {
        return Some("Someone already uses this address".to_string());
    }
    None
}

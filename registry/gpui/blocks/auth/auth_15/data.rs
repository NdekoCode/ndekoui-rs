pub const PRODUCT_NAME: &str = "Tarnfell";

pub const PREVIEW_CODE: &str = "7316";

pub const CODE_LENGTH: usize = 4;

pub const CHECK_MS: u64 = 800;

pub const DELETE_KEY: &str = "delete";

pub const KEYS: [&str; 12] = [
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "", "0", DELETE_KEY,
];

pub const WALKS: [(&str, &str); 3] = [
    ("Heron loop", "4 km, mostly flat"),
    ("Quarry stairs", "2 km, steep"),
    ("Old rail path", "9 km, shaded"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Welcome,
    Account,
    Code,
}

pub const SCREENS: [Screen; 3] = [Screen::Welcome, Screen::Account, Screen::Code];

impl Screen {
    pub fn key(self) -> &'static str {
        match self {
            Self::Welcome => "welcome",
            Self::Account => "account",
            Self::Code => "code",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Welcome => "Welcome",
            Self::Account => "Account",
            Self::Code => "Code",
        }
    }
}

pub fn screen_of(key: &str) -> Option<Screen> {
    SCREENS.into_iter().find(|screen| screen.key() == key)
}

pub fn typed_key_of(name: &str) -> Option<&'static str> {
    if name == "Backspace" {
        return Some(DELETE_KEY);
    }
    if name.is_empty() {
        return None;
    }
    KEYS.into_iter().find(|key| *key == name)
}

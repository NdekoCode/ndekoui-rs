pub const PRODUCT_NAME: &str = "Pebblewick";

pub const PREVIEW_PASSWORD: &str = "Lantern2046";

pub const PREVIEW_CODE: &str = "751902";

pub const WORK_MS: u64 = 900;

pub const PROMPT_MS: u64 = 1100;

pub const RESEND_SECONDS: u32 = 30;

pub const FALLBACK_NAME: &str = "Adaeze Fennimore";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Start,
    SignIn,
    SignUp,
    Verify,
    TwoFactor,
    Forgot,
    ResetSent,
    NewPassword,
    AddPasskey,
    Home,
}

impl Step {
    pub fn key(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::SignIn => "sign-in",
            Self::SignUp => "sign-up",
            Self::Verify => "verify",
            Self::TwoFactor => "two-factor",
            Self::Forgot => "forgot",
            Self::ResetSent => "reset-sent",
            Self::NewPassword => "new-password",
            Self::AddPasskey => "add-passkey",
            Self::Home => "home",
        }
    }

    pub fn footer(self) -> &'static str {
        match self {
            Self::Start => "A passkey never leaves your device",
            Self::SignIn => "Your password is only checked, never shown",
            Self::SignUp => "You can delete the account at any time",
            Self::Verify | Self::TwoFactor => "Codes change every 30 seconds",
            Self::Forgot | Self::ResetSent => "The link works once",
            Self::NewPassword => "Other devices are signed out",
            Self::AddPasskey => "You can add more later",
            Self::Home => "Signed in on this device",
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Passkey {
    pub id: usize,
    pub device: String,
    pub added: String,
}

const DEVICE_NAMES: [&str; 4] = [
    "This laptop",
    "Kitchen tablet",
    "Spare phone",
    "Security key",
];

pub fn first_passkeys() -> Vec<Passkey> {
    let phone = Passkey {
        id: 0,
        device: "Phone of Adaeze".to_string(),
        added: "Added on 12 May".to_string(),
    };
    vec![phone]
}

pub fn passkey_at(id: usize) -> Passkey {
    let index = id % DEVICE_NAMES.len();
    Passkey {
        id,
        device: DEVICE_NAMES[index].to_string(),
        added: "Added just now".to_string(),
    }
}

pub fn passkey_line_of(count: usize) -> String {
    match count {
        0 => "No passkeys. Your password is the only way in.".to_string(),
        1 => "1 passkey opens this account.".to_string(),
        _ => format!("{count} passkeys open this account."),
    }
}

pub const PRODUCT_NAME: &str = "Cinderwell";

pub const PERSON: &str = "Oriane Veldt";

pub const PERSON_EMAIL: &str = "oriane@cinderwell.example";

pub const SETUP_KEY: &str = "KR4T 5FEN 27QX MLOW";

pub const SETUP_LINK: &str =
    "otpauth://totp/Cinderwell:oriane?secret=KR4T5FEN27QXMLOW&issuer=Cinderwell";

pub const PREVIEW_CODE: &str = "482913";

pub const CHECK_MS: u64 = 900;

pub const SHEET_NAME: &str = "cinderwell-recovery-codes.txt";

pub const RECOVERY_CODES: [&str; 8] = [
    "fern-4821",
    "moss-7730",
    "clay-1956",
    "reed-6042",
    "oak-3318",
    "dune-9075",
    "pine-2264",
    "loam-5409",
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Scan,
    Codes,
}

impl Stage {
    pub fn key(self) -> &'static str {
        match self {
            Self::Scan => "scan",
            Self::Codes => "codes",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Scan => "Connect an authenticator app",
            Self::Codes => "Keep these recovery codes",
        }
    }

    pub fn line(self) -> &'static str {
        match self {
            Self::Scan => "Scan the square with the app, then type the six digits it shows.",
            Self::Codes => "Each one signs you in once if you lose your phone.",
        }
    }
}

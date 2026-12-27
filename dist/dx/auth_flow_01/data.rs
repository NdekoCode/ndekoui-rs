pub const PRODUCT_NAME: &str = "Thistledown";

pub const PREVIEW_PASSWORD: &str = "Orchard2046";

pub const PREVIEW_CODE: &str = "306184";

pub const WORK_MS: u64 = 900;

pub const RESEND_SECONDS: u32 = 30;

pub const FALLBACK_NAME: &str = "Ines Hallorand";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Step {
    SignIn,
    SignUp,
    Verify,
    TwoFactor,
    Forgot,
    ResetSent,
    NewPassword,
    Home,
}

impl Step {
    pub fn key(self) -> &'static str {
        match self {
            Self::SignIn => "sign-in",
            Self::SignUp => "sign-up",
            Self::Verify => "verify",
            Self::TwoFactor => "two-factor",
            Self::Forgot => "forgot",
            Self::ResetSent => "reset-sent",
            Self::NewPassword => "new-password",
            Self::Home => "home",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Scene {
    pub key: &'static str,
    pub title: &'static str,
    pub line: &'static str,
    pub card_title: &'static str,
    pub rows: [(&'static str, &'static str); 3],
}

const TODAY: Scene = Scene {
    key: "today",
    title: "The whole house on one list",
    line: "Shopping, repairs and whose turn it is, shared with the people you live with.",
    card_title: "Today at Quarry Lane",
    rows: [
        ("Water the tomatoes", "Tomas"),
        ("Call about the boiler", "You"),
        ("Oats, soap, lemons", "Adaeze"),
    ],
};

const START: Scene = Scene {
    key: "start",
    title: "Set up in one evening",
    line: "Name the house, invite the others, and the first list writes itself.",
    card_title: "Your first evening",
    rows: [
        ("Create your account", "Now"),
        ("Confirm your email", "Next"),
        ("Invite the house", "Later"),
    ],
};

const CHECKS: Scene = Scene {
    key: "checks",
    title: "Only the people you picked",
    line: "A code each time someone new signs in keeps the house list in the house.",
    card_title: "Signed in this week",
    rows: [
        ("Kitchen tablet", "Monday"),
        ("Phone of Tomas", "Tuesday"),
        ("This device", "Asking now"),
    ],
};

const RECOVERY: Scene = Scene {
    key: "recovery",
    title: "Nothing is lost",
    line: "Your lists stay as they are while you choose a new password.",
    card_title: "Kept safe for you",
    rows: [
        ("Lists", "4 open"),
        ("House members", "3 people"),
        ("Shared calendar", "Up to date"),
    ],
};

pub fn scene_of(step: Step) -> Scene {
    match step {
        Step::SignIn | Step::Home => TODAY,
        Step::SignUp => START,
        Step::Verify | Step::TwoFactor => CHECKS,
        Step::Forgot | Step::ResetSent | Step::NewPassword => RECOVERY,
    }
}

pub const CHORES: [(&str, &str); 4] = [
    ("Call about the boiler", "You"),
    ("Water the tomatoes", "Tomas Wrenbury"),
    ("Buy oats, soap and lemons", "Adaeze Fennimore"),
    ("Return the ladder", "Piet Lomanck"),
];

pub fn first_name_of(name: &str) -> String {
    let first = name.split_whitespace().next();
    first.unwrap_or(FALLBACK_NAME).to_string()
}

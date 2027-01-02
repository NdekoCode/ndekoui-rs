pub const PRODUCT_NAME: &str = "Quillmoor";

pub const KNOWN_EMAIL: &str = "ines@quillmoor.example";

pub const PREVIEW_PASSWORD: &str = "Harbour2046";

pub const CHECK_MS: u64 = 900;

pub const MISMATCH: &str = "That password does not match this account";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Email,
    Known,
    New,
    SignedIn,
    Created,
}

impl Stage {
    pub fn key(self) -> &'static str {
        match self {
            Self::Email => "email",
            Self::Known => "known",
            Self::New => "new",
            Self::SignedIn => "signed-in",
            Self::Created => "created",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Email => "Sign in or sign up",
            Self::Known => "Welcome back",
            Self::New => "Create your account",
            Self::SignedIn => "You are signed in",
            Self::Created => "Your account is ready",
        }
    }

    pub fn line(self) -> &'static str {
        match self {
            Self::Email => "Start with your email. We work out the rest.",
            Self::Known => "We know this address. Enter its password.",
            Self::New => "This address is new here. Two more things and you are in.",
            Self::SignedIn => "Your notebooks are where you left them.",
            Self::Created => "Your first notebook is waiting for you.",
        }
    }

    pub fn footer(self) -> &'static str {
        match self {
            Self::Email => "One form for new and returning people",
            Self::Known => "Not your account? Change the email above",
            Self::New => "Already have an account? Change the email above",
            Self::SignedIn => "Signed in on this device only",
            Self::Created => "A welcome email is on its way",
        }
    }

    pub fn is_settled(self) -> bool {
        matches!(self, Self::SignedIn | Self::Created)
    }
}

pub fn stage_for(email: &str) -> Stage {
    let is_known = email.trim().eq_ignore_ascii_case(KNOWN_EMAIL);
    if is_known {
        return Stage::Known;
    }
    Stage::New
}

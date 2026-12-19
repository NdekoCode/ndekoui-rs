use crate::components::lib::brand_logos::BrandSlug;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ProviderId {
    Google,
    GitHub,
    GitLab,
}

impl ProviderId {
    /// The provider's name in data attributes and press keys.
    pub fn value(self) -> &'static str {
        match self {
            Self::Google => "google",
            Self::GitHub => "github",
            Self::GitLab => "gitlab",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LinkStatus {
    Connected,
    Connecting,
    Disconnected,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Provider {
    pub id: ProviderId,
    pub name: &'static str,
    pub brand: BrandSlug,
    /// The account the provider signs in, once it is connected.
    pub account: &'static str,
    pub status: LinkStatus,
    pub connected_since: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DeviceKind {
    Laptop,
    Phone,
    Desktop,
    Tablet,
}

#[derive(Clone, Copy, PartialEq)]
pub struct SignedInDevice {
    pub id: &'static str,
    pub device: &'static str,
    pub kind: DeviceKind,
    /// Places are invented, like everyone in the sample.
    pub place: &'static str,
    pub last_active: &'static str,
    pub is_this_device: bool,
}

pub const EMAIL: &str = "dana@tidewell.example";

pub const TODAY: &str = "Nov 12, 2026";

pub const CODE_LENGTH: usize = 6;

/// A sample setup key: the word in it says it is one.
pub const SETUP_KEY: &str = "SAMP LE7K Q4TW DM2X";

/// What an authenticator app takes when the key is pasted.
pub const SETUP_KEY_TEXT: &str = "SAMPLE7KQ4TWDM2X";

pub const PROVIDERS: [Provider; 3] = [
    Provider {
        id: ProviderId::Google,
        name: "Google",
        brand: BrandSlug::Google,
        account: EMAIL,
        status: LinkStatus::Connected,
        connected_since: "Mar 3, 2024",
    },
    Provider {
        id: ProviderId::GitHub,
        name: "GitHub",
        brand: BrandSlug::GitHub,
        account: "dana-whitfield",
        status: LinkStatus::Disconnected,
        connected_since: "",
    },
    Provider {
        id: ProviderId::GitLab,
        name: "GitLab",
        brand: BrandSlug::GitLab,
        account: "dwhitfield",
        status: LinkStatus::Disconnected,
        connected_since: "",
    },
];

pub const DEVICES: [SignedInDevice; 4] = [
    SignedInDevice {
        id: "macbook",
        device: "Safari on a MacBook Air",
        kind: DeviceKind::Laptop,
        place: "Port Calder",
        last_active: "Active now",
        is_this_device: true,
    },
    SignedInDevice {
        id: "iphone",
        device: "Tidewell app on an iPhone",
        kind: DeviceKind::Phone,
        place: "Port Calder",
        last_active: "2 hours ago",
        is_this_device: false,
    },
    SignedInDevice {
        id: "windows",
        device: "Firefox on Windows",
        kind: DeviceKind::Desktop,
        place: "Lindenfeld",
        last_active: "Yesterday",
        is_this_device: false,
    },
    SignedInDevice {
        id: "tablet",
        device: "Chrome on an Android tablet",
        kind: DeviceKind::Tablet,
        place: "Harrowgate Bay",
        last_active: "Oct 28",
        is_this_device: false,
    },
];

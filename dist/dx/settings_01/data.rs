use super::settings_kit::{ChoiceOption, SettingsValues};

/// One of the three sections of the page: `profile`, `contact` or `region`.
pub type SectionId = &'static str;

/// The name of a profile value, as the page and its errors know it.
pub type ProfileField = &'static str;

/// The profile the page edits.
#[derive(Clone, Debug, PartialEq)]
pub struct ProfileValues {
    pub photo: String,
    pub name: String,
    pub username: String,
    pub title: String,
    pub bio: String,
    pub email: String,
    pub phone: String,
    pub show_email: bool,
    pub language: &'static str,
    pub time_zone: &'static str,
    pub week_start: &'static str,
    pub time_format: &'static str,
}

impl SettingsValues for ProfileValues {
    fn changed_keys(&self, draft: &Self) -> Vec<&'static str> {
        let differences = [
            ("photo", self.photo != draft.photo),
            ("name", self.name != draft.name),
            ("username", self.username != draft.username),
            ("title", self.title != draft.title),
            ("bio", self.bio != draft.bio),
            ("email", self.email != draft.email),
            ("phone", self.phone != draft.phone),
            ("showEmail", self.show_email != draft.show_email),
            ("language", self.language != draft.language),
            ("timeZone", self.time_zone != draft.time_zone),
            ("weekStart", self.week_start != draft.week_start),
            ("timeFormat", self.time_format != draft.time_format),
        ];
        let mut keys = Vec::new();
        for (key, differs) in differences {
            if differs {
                keys.push(key);
            }
        }
        keys
    }
}

/// The username the profile starts with; the avatar gradient is drawn from it.
pub const INITIAL_USERNAME: &str = "amara";

/// The profile as it was last saved, when the page opens.
pub fn initial_profile() -> ProfileValues {
    ProfileValues {
        photo: String::new(),
        name: "Amara Okafor".to_string(),
        username: INITIAL_USERNAME.to_string(),
        title: "Product designer".to_string(),
        bio: "Designs the onboarding and the reports. Ask me about empty states.".to_string(),
        email: "amara.okafor@tidewell.example".to_string(),
        phone: String::new(),
        show_email: true,
        language: "en-GB",
        time_zone: "africa-lagos",
        week_start: "monday",
        time_format: "24h",
    }
}

pub const PROFILE_HOST: &str = "tidewell.example/";

pub const BIO_MAX_LENGTH: usize = 160;

const MEGABYTE: u32 = 1024 * 1024;

pub const PHOTO_MAX_BYTES: u32 = 2 * MEGABYTE;

pub const PHOTO_TYPES: [&str; 3] = ["image/png", "image/jpeg", "image/webp"];

const PROFILE_KEYS: &[ProfileField] = &["photo", "name", "username", "title", "bio"];

const CONTACT_KEYS: &[ProfileField] = &["email", "phone", "showEmail"];

const REGION_KEYS: &[ProfileField] = &["language", "timeZone", "weekStart", "timeFormat"];

/// The values a section holds, so its tab can say it has unsaved changes.
pub fn section_keys_of(section: SectionId) -> &'static [ProfileField] {
    match section {
        "profile" => PROFILE_KEYS,
        "contact" => CONTACT_KEYS,
        _ => REGION_KEYS,
    }
}

pub const LANGUAGES: &[ChoiceOption] = &[
    ChoiceOption {
        value: "en-GB",
        label: "English (United Kingdom)",
    },
    ChoiceOption {
        value: "en-US",
        label: "English (United States)",
    },
    ChoiceOption {
        value: "fr-FR",
        label: "Français",
    },
    ChoiceOption {
        value: "pt-PT",
        label: "Português",
    },
    ChoiceOption {
        value: "sw",
        label: "Kiswahili",
    },
];

pub const TIME_ZONES: &[ChoiceOption] = &[
    ChoiceOption {
        value: "africa-lagos",
        label: "Lagos, West Africa Time",
    },
    ChoiceOption {
        value: "africa-kinshasa",
        label: "Kinshasa, West Africa Time",
    },
    ChoiceOption {
        value: "europe-london",
        label: "London, Greenwich Mean Time",
    },
    ChoiceOption {
        value: "europe-paris",
        label: "Paris, Central European Time",
    },
    ChoiceOption {
        value: "america-new-york",
        label: "New York, Eastern Time",
    },
    ChoiceOption {
        value: "asia-tokyo",
        label: "Tokyo, Japan Standard Time",
    },
];

pub const WEEK_STARTS: &[ChoiceOption] = &[
    ChoiceOption {
        value: "monday",
        label: "Monday",
    },
    ChoiceOption {
        value: "sunday",
        label: "Sunday",
    },
];

pub const TIME_FORMATS: &[ChoiceOption] = &[
    ChoiceOption {
        value: "24h",
        label: "24-hour",
    },
    ChoiceOption {
        value: "12h",
        label: "12-hour",
    },
];

/// The sample line under the time format, for `format`.
pub fn time_format_sample_of(format: &str) -> &'static str {
    if format == "12h" {
        return "A meeting at half past two shows as 2:30 PM";
    }
    "A meeting at half past two shows as 14:30"
}

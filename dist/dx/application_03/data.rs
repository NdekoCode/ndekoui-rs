use std::collections::BTreeMap;

use ndekoui_dioxus::icons::{
    BellIcon, Icon, MailIcon, MonitorIcon, SettingsIcon, SmartphoneIcon, UserIcon,
};

use super::settings_kit::{ChoiceOption, SettingsValues};

/// A page of the settings.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PageId {
    Profile,
    Notifications,
    Workspace,
}

/// The workspace as the sidebar shows it: its name follows the saved settings.
#[derive(Clone, PartialEq)]
pub struct Workspace {
    pub id: &'static str,
    pub name: String,
    pub member_count: u32,
}

pub struct NavItem {
    pub id: PageId,
    pub label: &'static str,
    pub icon: Icon,
}

/// Pages live in a static list, so the same page is the same address.
impl PartialEq for NavItem {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

#[derive(PartialEq)]
pub struct NavGroup {
    pub id: &'static str,
    pub label: Option<&'static str>,
    pub items: &'static [NavItem],
}

/// A teammate. Their face is drawn from their id; the signed-in person's name, title and photo
/// come from the profile as last saved.
#[derive(PartialEq)]
pub struct Person {
    pub id: &'static str,
}

pub const WORKSPACE_ID: &str = "lattice";

pub const CURRENT_USER_ID: &str = "amara";

pub const PEOPLE: &[Person] = &[
    Person { id: "amara" },
    Person { id: "lucas" },
    Person { id: "priya" },
    Person { id: "mateo" },
    Person { id: "hana" },
    Person { id: "jonas" },
];

pub const SETTINGS_GROUPS: &[NavGroup] = &[
    NavGroup {
        id: "account",
        label: Some("Account"),
        items: &[
            NavItem {
                id: PageId::Profile,
                label: "Profile",
                icon: UserIcon,
            },
            NavItem {
                id: PageId::Notifications,
                label: "Notifications",
                icon: BellIcon,
            },
        ],
    },
    NavGroup {
        id: "workspace",
        label: Some("Workspace"),
        items: &[NavItem {
            id: PageId::Workspace,
            label: "General",
            icon: SettingsIcon,
        }],
    },
];

/// One of the three sections of the profile page: `profile`, `contact` or `region`.
pub type ProfileSectionId = &'static str;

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
        email: "amara.okafor@lattice.example".to_string(),
        phone: String::new(),
        show_email: true,
        language: "en-GB",
        time_zone: "africa-lagos",
        week_start: "monday",
        time_format: "24h",
    }
}

pub const PROFILE_HOST: &str = "lattice.example/";

pub const BIO_MAX_LENGTH: usize = 160;

const MEGABYTE: u32 = 1024 * 1024;

pub const PHOTO_MAX_BYTES: u32 = 2 * MEGABYTE;

pub const PHOTO_TYPES: [&str; 3] = ["image/png", "image/jpeg", "image/webp"];

const PROFILE_KEYS: &[ProfileField] = &["photo", "name", "username", "title", "bio"];

const CONTACT_KEYS: &[ProfileField] = &["email", "phone", "showEmail"];

const REGION_KEYS: &[ProfileField] = &["language", "timeZone", "weekStart", "timeFormat"];

/// The values a profile section holds, so its tab can say it has unsaved changes.
pub fn profile_section_keys_of(section: ProfileSectionId) -> &'static [ProfileField] {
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

/// One of the three channels: `email`, `push` or `desktop`.
pub type ChannelId = &'static str;

/// The name of a value the page saves.
pub type NotificationKey = &'static str;

/// The name of a value a switch turns on or off.
pub type SwitchKey = &'static str;

/// What the page edits: the switches by name, how emails are grouped and the quiet hours.
#[derive(Clone, Debug, PartialEq)]
pub struct NotificationValues {
    pub switches: BTreeMap<SwitchKey, bool>,
    /// `instant`, `hourly` or `daily`.
    pub email_delivery: &'static str,
    pub quiet_from: &'static str,
    pub quiet_to: &'static str,
}

impl NotificationValues {
    pub fn is_on(&self, key: SwitchKey) -> bool {
        let value = self.switches.get(key);
        value.copied().unwrap_or(false)
    }
}

impl SettingsValues for NotificationValues {
    fn changed_keys(&self, draft: &Self) -> Vec<&'static str> {
        let mut keys = Vec::new();
        for (key, is_on) in &self.switches {
            let differs = draft.is_on(key) != *is_on;
            if differs {
                keys.push(*key);
            }
        }
        let differences = [
            ("emailDelivery", self.email_delivery != draft.email_delivery),
            ("quietFrom", self.quiet_from != draft.quiet_from),
            ("quietTo", self.quiet_to != draft.quiet_to),
        ];
        for (key, differs) in differences {
            if differs {
                keys.push(key);
            }
        }
        keys
    }
}

const INITIAL_SWITCHES: [(SwitchKey, bool); 20] = [
    ("emailOn", true),
    ("emailMentions", true),
    ("emailAssigned", true),
    ("emailComments", false),
    ("emailStatus", false),
    ("emailDue", true),
    ("emailWeekly", true),
    ("pushOn", true),
    ("pushMentions", true),
    ("pushAssigned", true),
    ("pushComments", true),
    ("pushDue", false),
    ("quietHours", true),
    ("desktopOn", false),
    ("desktopMentions", true),
    ("desktopAssigned", true),
    ("desktopComments", false),
    ("desktopStatus", false),
    ("desktopSound", false),
    ("desktopPreview", true),
];

/// The settings as they were last saved, when the page opens.
pub fn initial_notifications() -> NotificationValues {
    let switches = BTreeMap::from(INITIAL_SWITCHES);
    NotificationValues {
        switches,
        email_delivery: "hourly",
        quiet_from: "21:00",
        quiet_to: "08:00",
    }
}

pub struct ChannelEvent {
    pub key: SwitchKey,
    pub label: &'static str,
    pub line: &'static str,
}

pub struct Channel {
    pub id: ChannelId,
    pub label: &'static str,
    pub icon: Icon,
    pub master_key: SwitchKey,
    pub master_label: &'static str,
    pub master_line: &'static str,
    pub events_title: &'static str,
    pub off_line: &'static str,
    pub keys: &'static [NotificationKey],
    pub events: &'static [ChannelEvent],
}

const MENTIONS: ChannelEvent = ChannelEvent {
    key: "",
    label: "Mentions",
    line: "Someone writes @amara in a task or a comment",
};

const ASSIGNED: ChannelEvent = ChannelEvent {
    key: "",
    label: "Assigned to you",
    line: "A task lands on your list",
};

const COMMENTS: ChannelEvent = ChannelEvent {
    key: "",
    label: "Comments on your tasks",
    line: "Replies on tasks you created or own",
};

const STATUS: ChannelEvent = ChannelEvent {
    key: "",
    label: "Status changes",
    line: "Tasks you follow move to another status",
};

pub static CHANNELS: [Channel; 3] = [
    Channel {
        id: "email",
        label: "Email",
        icon: MailIcon,
        master_key: "emailOn",
        master_label: "Email notifications",
        master_line: "Sent to amara.okafor@lattice.example",
        events_title: "What reaches your inbox",
        off_line: "Email is off. Turn it on to choose what reaches your inbox",
        keys: &[
            "emailOn",
            "emailMentions",
            "emailAssigned",
            "emailComments",
            "emailStatus",
            "emailDue",
            "emailWeekly",
            "emailDelivery",
        ],
        events: &[
            ChannelEvent {
                key: "emailMentions",
                ..MENTIONS
            },
            ChannelEvent {
                key: "emailAssigned",
                ..ASSIGNED
            },
            ChannelEvent {
                key: "emailComments",
                ..COMMENTS
            },
            ChannelEvent {
                key: "emailStatus",
                ..STATUS
            },
            ChannelEvent {
                key: "emailDue",
                label: "Due date reminders",
                line: "The morning a task of yours is due",
            },
            ChannelEvent {
                key: "emailWeekly",
                label: "Weekly summary",
                line: "Monday morning: your hours and what closed last week",
            },
        ],
    },
    Channel {
        id: "push",
        label: "Mobile push",
        icon: SmartphoneIcon,
        master_key: "pushOn",
        master_label: "Push notifications",
        master_line: "On the 2 phones signed in to Lattice Studio",
        events_title: "What buzzes your phone",
        off_line: "Push is off. Turn it on to choose what reaches your phone",
        keys: &[
            "pushOn",
            "pushMentions",
            "pushAssigned",
            "pushComments",
            "pushDue",
            "quietHours",
            "quietFrom",
            "quietTo",
        ],
        events: &[
            ChannelEvent {
                key: "pushMentions",
                ..MENTIONS
            },
            ChannelEvent {
                key: "pushAssigned",
                ..ASSIGNED
            },
            ChannelEvent {
                key: "pushComments",
                ..COMMENTS
            },
            ChannelEvent {
                key: "pushDue",
                label: "Due date reminders",
                line: "An hour before a task of yours is due",
            },
        ],
    },
    Channel {
        id: "desktop",
        label: "Desktop",
        icon: MonitorIcon,
        master_key: "desktopOn",
        master_label: "Desktop notifications",
        master_line: "In this browser while Lattice Studio is open",
        events_title: "What pops up on screen",
        off_line: "Desktop is off. Turn it on to choose what pops up on screen",
        keys: &[
            "desktopOn",
            "desktopMentions",
            "desktopAssigned",
            "desktopComments",
            "desktopStatus",
            "desktopSound",
            "desktopPreview",
        ],
        events: &[
            ChannelEvent {
                key: "desktopMentions",
                ..MENTIONS
            },
            ChannelEvent {
                key: "desktopAssigned",
                ..ASSIGNED
            },
            ChannelEvent {
                key: "desktopComments",
                ..COMMENTS
            },
            ChannelEvent {
                key: "desktopStatus",
                ..STATUS
            },
        ],
    },
];

pub const DELIVERIES: &[ChoiceOption] = &[
    ChoiceOption {
        value: "instant",
        label: "Instant",
    },
    ChoiceOption {
        value: "hourly",
        label: "Hourly",
    },
    ChoiceOption {
        value: "daily",
        label: "Daily",
    },
];

/// The line under the delivery choice, for `delivery`.
pub fn delivery_line_of(delivery: &str) -> &'static str {
    match delivery {
        "instant" => "One email per notification, as it happens",
        "daily" => "One email at 8:00 with the day before",
        _ => "One email an hour at most, grouping what happened",
    }
}

pub const QUIET_TIMES: &[ChoiceOption] = &[
    ChoiceOption {
        value: "18:00",
        label: "18:00",
    },
    ChoiceOption {
        value: "19:00",
        label: "19:00",
    },
    ChoiceOption {
        value: "20:00",
        label: "20:00",
    },
    ChoiceOption {
        value: "21:00",
        label: "21:00",
    },
    ChoiceOption {
        value: "22:00",
        label: "22:00",
    },
    ChoiceOption {
        value: "23:00",
        label: "23:00",
    },
    ChoiceOption {
        value: "06:00",
        label: "06:00",
    },
    ChoiceOption {
        value: "07:00",
        label: "07:00",
    },
    ChoiceOption {
        value: "08:00",
        label: "08:00",
    },
    ChoiceOption {
        value: "09:00",
        label: "09:00",
    },
];

/// One of the sections of the workspace page: `general`, `members` or `danger`.
pub type WorkspaceSectionId = &'static str;

/// The name of a value the page saves, as React names it.
pub type WorkspaceField = &'static str;

#[derive(Clone, Debug, PartialEq)]
pub struct WorkspaceValues {
    pub name: String,
    pub slug: String,
    pub time_zone: &'static str,
    /// `member`, `viewer` or `guest`.
    pub default_role: &'static str,
    /// `admins` or `admins-members`.
    pub invite_policy: &'static str,
    pub approve_joins: bool,
    pub allowed_domain: String,
}

impl SettingsValues for WorkspaceValues {
    fn changed_keys(&self, draft: &Self) -> Vec<&'static str> {
        let differences = [
            ("name", self.name != draft.name),
            ("slug", self.slug != draft.slug),
            ("timeZone", self.time_zone != draft.time_zone),
            ("defaultRole", self.default_role != draft.default_role),
            ("invitePolicy", self.invite_policy != draft.invite_policy),
            ("approveJoins", self.approve_joins != draft.approve_joins),
            ("allowedDomain", self.allowed_domain != draft.allowed_domain),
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

/// The settings as they were last saved, when the page opens.
pub fn initial_workspace() -> WorkspaceValues {
    WorkspaceValues {
        name: "Lattice Studio".to_string(),
        slug: "lattice-studio".to_string(),
        time_zone: "africa-lagos",
        default_role: "member",
        invite_policy: "admins-members",
        approve_joins: true,
        allowed_domain: "lattice.example".to_string(),
    }
}

pub const WORKSPACE_HOST: &str = "app.lattice.example/";

pub struct WorkspaceFacts {
    pub members: u32,
    pub projects: u32,
    pub tasks: u32,
    pub grace_days: u32,
    pub deletion_date: &'static str,
}

pub const WORKSPACE_FACTS: WorkspaceFacts = WorkspaceFacts {
    members: 14,
    projects: 6,
    tasks: 1284,
    grace_days: 14,
    deletion_date: "19 November 2026",
};

/// The values a workspace section holds, for the dot on its tab.
pub fn workspace_section_keys_of(section: WorkspaceSectionId) -> &'static [WorkspaceField] {
    match section {
        "general" => &["name", "slug", "timeZone"],
        "members" => &[
            "defaultRole",
            "invitePolicy",
            "approveJoins",
            "allowedDomain",
        ],
        _ => &[],
    }
}

/// The workspace section that holds `field`.
pub fn workspace_field_section_of(field: WorkspaceField) -> WorkspaceSectionId {
    match field {
        "name" | "slug" | "timeZone" => "general",
        _ => "members",
    }
}

#[derive(PartialEq)]
pub struct RoleOption {
    pub value: &'static str,
    pub label: &'static str,
    pub line: &'static str,
    /// How many people hold the role today, so the choice reads against real numbers.
    pub holders: u32,
}

pub const ROLE_OPTIONS: &[RoleOption] = &[
    RoleOption {
        value: "member",
        label: "Member",
        line: "Creates and edits tasks, tracks time, sees every project",
        holders: 11,
    },
    RoleOption {
        value: "viewer",
        label: "Viewer",
        line: "Reads and comments, cannot track time or edit",
        holders: 2,
    },
    RoleOption {
        value: "guest",
        label: "Guest",
        line: "Sees only the projects someone invites them to",
        holders: 1,
    },
];

pub const INVITE_POLICIES: &[ChoiceOption] = &[
    ChoiceOption {
        value: "admins",
        label: "Admins only",
    },
    ChoiceOption {
        value: "admins-members",
        label: "Admins and members",
    },
];

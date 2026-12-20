use std::collections::BTreeMap;

use ndekoui_leptos::icons::{Icon, MailIcon, MonitorIcon, SmartphoneIcon};

use super::settings_kit::{ChoiceOption, SettingsValues};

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
        master_line: "Sent to amara.okafor@tidewell.example",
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
        master_line: "On the 2 phones signed in to Tidewell",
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
        master_line: "In this browser while Tidewell is open",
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

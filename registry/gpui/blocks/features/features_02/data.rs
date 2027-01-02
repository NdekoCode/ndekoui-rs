use ndekoui_gpui::icons::{
    CommandIcon, HistoryIcon, Icon, MessageSquareTextIcon, MoonIcon, ShuffleIcon, UsersIcon,
};

pub struct Feature {
    pub icon: Icon,
    pub title: &'static str,
    pub description: &'static str,
    pub shortcut: Option<&'static str>,
}

#[derive(Clone)]
pub struct Section {
    pub eyebrow: &'static str,
    pub title: &'static str,
    pub description: &'static str,
}

pub const SECTION: Section = Section {
    eyebrow: "Inside Driftdesk",
    title: "A shared inbox that stays calm on a busy Monday",
    description: "Small decisions, made once, so the team answers faster without stepping on each other.",
};

pub const FEATURES: &[Feature] = &[
    Feature {
        icon: UsersIcon,
        title: "Collision notice",
        description: "See that a teammate is already replying before you write a word",
        shortcut: None,
    },
    Feature {
        icon: CommandIcon,
        title: "Saved replies",
        description: "Type a slash to insert an answer, then edit it like your own",
        shortcut: Some("/"),
    },
    Feature {
        icon: ShuffleIcon,
        title: "Routing rules",
        description: "Billing questions go to billing, bug reports to whoever is on call",
        shortcut: None,
    },
    Feature {
        icon: MoonIcon,
        title: "Quiet hours",
        description: "Notifications pause outside each person’s working hours, then catch up",
        shortcut: None,
    },
    Feature {
        icon: HistoryIcon,
        title: "Customer history",
        description: "Earlier conversations and orders sit beside the one you are reading",
        shortcut: None,
    },
    Feature {
        icon: MessageSquareTextIcon,
        title: "Private notes",
        description: "Mention a colleague inside a thread without the customer seeing it",
        shortcut: Some("N"),
    },
];

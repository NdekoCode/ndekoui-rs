use ndekoui_gpui::icons::{ClockIcon, GlobeIcon, Icon, MailIcon};

pub struct ContactDetail {
    pub icon: Icon,
    pub label: &'static str,
    pub value: &'static str,
    pub href: Option<&'static str>,
}

#[derive(Clone)]
pub struct Section {
    pub title: &'static str,
    pub description: &'static str,
}

#[derive(Clone)]
pub struct TeamSize {
    pub value: &'static str,
    pub label: &'static str,
}

pub const SECTION: Section = Section {
    title: "Talk to the people who build Driftdesk",
    description: "Tell us how your team answers customers today. We reply with a setup that fits, and a trial workspace if you want one.",
};

pub const CONTACT_DETAILS: &[ContactDetail] = &[
    ContactDetail {
        icon: MailIcon,
        label: "Email",
        value: "sales@driftdesk.example",
        href: Some("mailto:sales@driftdesk.example"),
    },
    ContactDetail {
        icon: ClockIcon,
        label: "Reply time",
        value: "Within one working day, Monday to Friday",
        href: None,
    },
    ContactDetail {
        icon: GlobeIcon,
        label: "Team",
        value: "Kinshasa, Lisbon and Nairobi",
        href: None,
    },
];

pub const TEAM_SIZES: &[TeamSize] = &[
    TeamSize {
        value: "1-10",
        label: "1 to 10 people",
    },
    TeamSize {
        value: "11-50",
        label: "11 to 50 people",
    },
    TeamSize {
        value: "51-200",
        label: "51 to 200 people",
    },
    TeamSize {
        value: "201+",
        label: "More than 200 people",
    },
];

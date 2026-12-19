use super::settings_kit::{ChoiceOption, SettingsValues};

/// One of the sections: `general`, `members` or `danger`.
pub type SectionId = &'static str;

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

/// The address the workspace was created with. Its mark is drawn from it, so renaming keeps
/// the mark.
pub const INITIAL_SLUG: &str = "tidewell-studio";

/// The settings as they were last saved, when the page opens.
pub fn initial_workspace() -> WorkspaceValues {
    WorkspaceValues {
        name: "Tidewell Studio".to_string(),
        slug: INITIAL_SLUG.to_string(),
        time_zone: "africa-lagos",
        default_role: "member",
        invite_policy: "admins-members",
        approve_joins: true,
        allowed_domain: "tidewell.example".to_string(),
    }
}

pub const WORKSPACE_HOST: &str = "app.tidewell.example/";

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

/// The values a section holds, for the dot on its tab.
pub fn section_keys_of(section: SectionId) -> &'static [WorkspaceField] {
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

/// The section that holds `field`.
pub fn field_section_of(field: WorkspaceField) -> SectionId {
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

use ndekoui_gpui::icons::{CheckIcon, ClockIcon, Icon, MinusIcon, MoonIcon};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    Tracking,
    Online,
    Away,
    Offline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoleName {
    Manager,
    Member,
    Viewer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Member {
    pub id: &'static str,
    pub name: &'static str,
    pub email: &'static str,
    pub title: &'static str,
    pub role: RoleName,
    pub presence: Presence,
    pub is_you: bool,
}

pub struct PresenceMeta {
    pub label: &'static str,
    pub color: &'static str,
    pub glyph: Icon,
}

#[derive(Clone)]
pub struct RoleMeta {
    pub label: &'static str,
    pub description: &'static str,
    pub color: &'static str,
}

pub fn presence_meta_of(presence: Presence) -> PresenceMeta {
    match presence {
        Presence::Tracking => PresenceMeta {
            label: "Tracking time",
            color: "var(--primary)",
            glyph: ClockIcon,
        },
        Presence::Online => PresenceMeta {
            label: "Online",
            color: "var(--success)",
            glyph: CheckIcon,
        },
        Presence::Away => PresenceMeta {
            label: "Away",
            color: "var(--warning)",
            glyph: MoonIcon,
        },
        Presence::Offline => PresenceMeta {
            label: "Offline",
            color: "var(--muted-foreground)",
            glyph: MinusIcon,
        },
    }
}

pub fn role_meta_of(role: RoleName) -> RoleMeta {
    match role {
        RoleName::Manager => RoleMeta {
            label: "Manager",
            description: "Edits the team, its members and their plans",
            color: "var(--primary)",
        },
        RoleName::Member => RoleMeta {
            label: "Member",
            description: "Works on tasks and tracks time",
            color: "var(--info)",
        },
        RoleName::Viewer => RoleMeta {
            label: "Viewer",
            description: "Sees tasks and reports, changes nothing",
            color: "var(--muted-foreground)",
        },
    }
}

pub const ROLE_ORDER: [RoleName; 3] = [RoleName::Manager, RoleName::Member, RoleName::Viewer];

pub fn role_value_of(role: RoleName) -> &'static str {
    match role {
        RoleName::Manager => "manager",
        RoleName::Member => "member",
        RoleName::Viewer => "viewer",
    }
}

pub fn role_of_value(value: &str) -> Option<RoleName> {
    ROLE_ORDER
        .into_iter()
        .find(|role| role_value_of(*role) == value)
}

pub const MEMBERS: [Member; 6] = [
    Member {
        id: "amara",
        name: "Amara Okafor",
        email: "amara@example.com",
        title: "Product designer",
        role: RoleName::Manager,
        presence: Presence::Tracking,
        is_you: true,
    },
    Member {
        id: "leo",
        name: "Léo Martin",
        email: "leo@example.com",
        title: "Frontend engineer",
        role: RoleName::Member,
        presence: Presence::Online,
        is_you: false,
    },
    Member {
        id: "sana",
        name: "Sana Iqbal",
        email: "sana@example.com",
        title: "Backend engineer",
        role: RoleName::Member,
        presence: Presence::Tracking,
        is_you: false,
    },
    Member {
        id: "tomas",
        name: "Tomás Rivera",
        email: "tomas@example.com",
        title: "QA engineer",
        role: RoleName::Member,
        presence: Presence::Away,
        is_you: false,
    },
    Member {
        id: "mei",
        name: "Mei Lin",
        email: "mei@example.com",
        title: "Content designer",
        role: RoleName::Viewer,
        presence: Presence::Offline,
        is_you: false,
    },
    Member {
        id: "jonas",
        name: "Jonas Weber",
        email: "jonas@example.com",
        title: "Data analyst",
        role: RoleName::Member,
        presence: Presence::Online,
        is_you: false,
    },
];

pub fn member_by_id(member_id: &str) -> Member {
    let found = MEMBERS.iter().find(|member| member.id == member_id);
    if let Some(member) = found {
        return *member;
    }
    MEMBERS[0]
}

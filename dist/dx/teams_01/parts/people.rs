//! The people of the teams demos, with their presence and their role.

use ndekoui_dioxus::icons::{CheckIcon, ClockIcon, Icon, MinusIcon, MoonIcon};

/// Where a member stands right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    Tracking,
    Online,
    Away,
    Offline,
}

/// What a member may do in a team.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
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
    pub role: Role,
    pub presence: Presence,
    pub is_you: bool,
}

/// How a presence reads and looks.
pub struct PresenceMeta {
    pub label: &'static str,
    pub color: &'static str,
    pub glyph: Icon,
}

/// How a role reads and looks.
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

pub fn role_meta_of(role: Role) -> RoleMeta {
    match role {
        Role::Manager => RoleMeta {
            label: "Manager",
            description: "Edits the team, its members and their plans",
            color: "var(--primary)",
        },
        Role::Member => RoleMeta {
            label: "Member",
            description: "Works on tasks and tracks time",
            color: "var(--info)",
        },
        Role::Viewer => RoleMeta {
            label: "Viewer",
            description: "Sees tasks and reports, changes nothing",
            color: "var(--muted-foreground)",
        },
    }
}

pub const ROLE_ORDER: [Role; 3] = [Role::Manager, Role::Member, Role::Viewer];

/// The value a menu gives the role.
pub fn role_value_of(role: Role) -> &'static str {
    match role {
        Role::Manager => "manager",
        Role::Member => "member",
        Role::Viewer => "viewer",
    }
}

/// The role a menu value names, if it names one.
pub fn role_of_value(value: &str) -> Option<Role> {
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
        role: Role::Manager,
        presence: Presence::Tracking,
        is_you: true,
    },
    Member {
        id: "leo",
        name: "Léo Martin",
        email: "leo@example.com",
        title: "Frontend engineer",
        role: Role::Member,
        presence: Presence::Online,
        is_you: false,
    },
    Member {
        id: "sana",
        name: "Sana Iqbal",
        email: "sana@example.com",
        title: "Backend engineer",
        role: Role::Member,
        presence: Presence::Tracking,
        is_you: false,
    },
    Member {
        id: "tomas",
        name: "Tomás Rivera",
        email: "tomas@example.com",
        title: "QA engineer",
        role: Role::Member,
        presence: Presence::Away,
        is_you: false,
    },
    Member {
        id: "mei",
        name: "Mei Lin",
        email: "mei@example.com",
        title: "Content designer",
        role: Role::Viewer,
        presence: Presence::Offline,
        is_you: false,
    },
    Member {
        id: "jonas",
        name: "Jonas Weber",
        email: "jonas@example.com",
        title: "Data analyst",
        role: Role::Member,
        presence: Presence::Online,
        is_you: false,
    },
];

/// The member with `member_id`, or the first one.
pub fn member_by_id(member_id: &str) -> Member {
    let found = MEMBERS.iter().find(|member| member.id == member_id);
    if let Some(member) = found {
        return *member;
    }
    MEMBERS[0]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoleName {
    Manager,
    Member,
    Viewer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Member {
    pub name: &'static str,
    pub email: &'static str,
    pub role: RoleName,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invitation {
    pub id: String,
    pub email: String,
    pub role: RoleName,
    pub invited_by: &'static str,
    pub sent_label: &'static str,
}

#[derive(Clone)]
pub struct RoleOption {
    pub value: RoleName,
    pub label: &'static str,
    pub line: &'static str,
}

pub const TEAM_NAME: &str = "Product";

pub const CURRENT_USER_NAME: &str = "Amara Okafor";

pub const ROLE_OPTIONS: &[RoleOption] = &[
    RoleOption {
        value: RoleName::Member,
        label: "Member",
        line: "Creates tasks, tracks time and edits the board",
    },
    RoleOption {
        value: RoleName::Manager,
        label: "Manager",
        line: "Also invites people and changes the team’s settings",
    },
    RoleOption {
        value: RoleName::Viewer,
        label: "Viewer",
        line: "Reads tasks and reports without editing them",
    },
];

pub fn role_label_of(role: RoleName) -> &'static str {
    match role {
        RoleName::Manager => "Manager",
        RoleName::Member => "Member",
        RoleName::Viewer => "Viewer",
    }
}

pub const MEMBERS: &[Member] = &[
    Member {
        name: "Amara Okafor",
        email: "amara@lattice.example",
        role: RoleName::Manager,
    },
    Member {
        name: "Lucas Moreau",
        email: "lucas@lattice.example",
        role: RoleName::Manager,
    },
    Member {
        name: "Priya Raman",
        email: "priya@lattice.example",
        role: RoleName::Member,
    },
    Member {
        name: "Mateo Silva",
        email: "mateo@lattice.example",
        role: RoleName::Member,
    },
    Member {
        name: "Hana Kobayashi",
        email: "hana@lattice.example",
        role: RoleName::Member,
    },
    Member {
        name: "Jonas Weber",
        email: "jonas@lattice.example",
        role: RoleName::Viewer,
    },
];

fn invitation_of(
    id: &str,
    email: &str,
    role: RoleName,
    invited_by: &'static str,
    sent_label: &'static str,
) -> Invitation {
    Invitation {
        id: id.to_string(),
        email: email.to_string(),
        role,
        invited_by,
        sent_label,
    }
}

pub fn first_invitations() -> Vec<Invitation> {
    vec![
        invitation_of(
            "invite-noor",
            "noor.haddad@lattice.example",
            RoleName::Member,
            "Lucas Moreau",
            "Sent 2 days ago",
        ),
        invitation_of(
            "invite-kofi",
            "kofi.mensah@lattice.example",
            RoleName::Viewer,
            "Amara Okafor",
            "Sent this morning",
        ),
        invitation_of(
            "invite-ines",
            "ines.carvalho@northfield.example",
            RoleName::Member,
            "Amara Okafor",
            "Sent last week",
        ),
    ]
}

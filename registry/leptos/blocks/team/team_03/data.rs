//! The team, its members and the invitations still waiting for an answer.

/// What a member may do in the team.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Manager,
    Member,
    Viewer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Member {
    pub name: &'static str,
    pub email: &'static str,
    pub role: Role,
}

/// An invitation sent and not taken yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invitation {
    pub id: String,
    pub email: String,
    pub role: Role,
    pub invited_by: &'static str,
    pub sent_label: &'static str,
}

/// A role to pick for the people invited, with what it lets them do.
pub struct RoleOption {
    pub value: Role,
    pub label: &'static str,
    pub line: &'static str,
}

pub const TEAM_NAME: &str = "Product";

pub const CURRENT_USER_NAME: &str = "Amara Okafor";

pub const ROLE_OPTIONS: &[RoleOption] = &[
    RoleOption {
        value: Role::Member,
        label: "Member",
        line: "Creates tasks, tracks time and edits the board",
    },
    RoleOption {
        value: Role::Manager,
        label: "Manager",
        line: "Also invites people and changes the team’s settings",
    },
    RoleOption {
        value: Role::Viewer,
        label: "Viewer",
        line: "Reads tasks and reports without editing them",
    },
];

pub fn role_label_of(role: Role) -> &'static str {
    match role {
        Role::Manager => "Manager",
        Role::Member => "Member",
        Role::Viewer => "Viewer",
    }
}

pub const MEMBERS: &[Member] = &[
    Member {
        name: "Amara Okafor",
        email: "amara@lattice.example",
        role: Role::Manager,
    },
    Member {
        name: "Lucas Moreau",
        email: "lucas@lattice.example",
        role: Role::Manager,
    },
    Member {
        name: "Priya Raman",
        email: "priya@lattice.example",
        role: Role::Member,
    },
    Member {
        name: "Mateo Silva",
        email: "mateo@lattice.example",
        role: Role::Member,
    },
    Member {
        name: "Hana Kobayashi",
        email: "hana@lattice.example",
        role: Role::Member,
    },
    Member {
        name: "Jonas Weber",
        email: "jonas@lattice.example",
        role: Role::Viewer,
    },
];

fn invitation_of(
    id: &str,
    email: &str,
    role: Role,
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

/// The invitations waiting when the page opens.
pub fn first_invitations() -> Vec<Invitation> {
    vec![
        invitation_of(
            "invite-noor",
            "noor.haddad@lattice.example",
            Role::Member,
            "Lucas Moreau",
            "Sent 2 days ago",
        ),
        invitation_of(
            "invite-kofi",
            "kofi.mensah@lattice.example",
            Role::Viewer,
            "Amara Okafor",
            "Sent this morning",
        ),
        invitation_of(
            "invite-ines",
            "ines.carvalho@northfield.example",
            Role::Member,
            "Amara Okafor",
            "Sent last week",
        ),
    ]
}

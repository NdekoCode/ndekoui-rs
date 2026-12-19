#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RoleId {
    Owner,
    Admin,
    Member,
    Guest,
}

pub struct Role {
    pub id: RoleId,
    pub name: &'static str,
}

#[derive(PartialEq, Eq)]
pub struct Member {
    pub id: &'static str,
    pub name: &'static str,
    pub email: &'static str,
    pub role_id: RoleId,
}

pub const TEAM_NAME: &str = "Mossline Web";

pub const ROLES: &[Role] = &[
    Role {
        id: RoleId::Owner,
        name: "Owner",
    },
    Role {
        id: RoleId::Admin,
        name: "Admin",
    },
    Role {
        id: RoleId::Member,
        name: "Member",
    },
    Role {
        id: RoleId::Guest,
        name: "Guest",
    },
];

pub const MEMBERS: &[Member] = &[
    Member {
        id: "amara",
        name: "Amara Okafor",
        email: "amara@example.com",
        role_id: RoleId::Owner,
    },
    Member {
        id: "leo",
        name: "Léo Martin",
        email: "leo@example.com",
        role_id: RoleId::Admin,
    },
    Member {
        id: "sana",
        name: "Sana Iqbal",
        email: "sana@example.com",
        role_id: RoleId::Member,
    },
    Member {
        id: "tomas",
        name: "Tomás Rivera",
        email: "tomas@example.com",
        role_id: RoleId::Member,
    },
    Member {
        id: "mei",
        name: "Mei Lin",
        email: "mei@example.com",
        role_id: RoleId::Admin,
    },
    Member {
        id: "ines",
        name: "Inês Duarte",
        email: "ines@example.com",
        role_id: RoleId::Guest,
    },
];

pub const INITIAL_QUERY: &str = "Rafael";

pub const INITIAL_ROLES: &[RoleId] = &[RoleId::Admin];

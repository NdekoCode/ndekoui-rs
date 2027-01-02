#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoleName {
    Owner,
    Admin,
    Editor,
    Viewer,
}

pub const ROLES: [RoleName; 4] = [
    RoleName::Owner,
    RoleName::Admin,
    RoleName::Editor,
    RoleName::Viewer,
];

impl RoleName {
    pub fn label(self) -> &'static str {
        match self {
            Self::Owner => "Owner",
            Self::Admin => "Admin",
            Self::Editor => "Editor",
            Self::Viewer => "Viewer",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Owner => "Everything, billing included",
            Self::Admin => "People and settings",
            Self::Editor => "Creates and changes work",
            Self::Viewer => "Reads and comments",
        }
    }

    pub fn named(label: &str) -> Self {
        let mut roles = ROLES.into_iter();
        let found = roles.find(|role| role.label() == label);
        found.unwrap_or(Self::Viewer)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Member {
    pub id: u32,
    pub name: &'static str,
    pub email: &'static str,
    pub role: RoleName,
    pub seen: &'static str,
    pub is_you: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invitation {
    pub email: String,
    pub role: RoleName,
    pub sent: &'static str,
    pub is_expired: bool,
}

const SEATS: usize = 10;

pub const EVERYONE: &str = "Everyone";

#[derive(Clone, Debug, PartialEq)]
pub struct Team {
    pub members: Vec<Member>,
    pub invitations: Vec<Invitation>,
    pub query: String,
    pub filter: String,
    pub email: String,
    pub role: RoleName,
    pub email_error: Option<String>,
    pub leaving: Option<u32>,
    pub leaving_name: &'static str,
    pub spoken: String,
}

fn member(
    id: u32,
    name: &'static str,
    email: &'static str,
    role: RoleName,
    seen: &'static str,
) -> Member {
    Member {
        id,
        name,
        email,
        role,
        seen,
        is_you: id == 1,
    }
}

impl Team {
    pub fn new() -> Self {
        Self {
            members: vec![
                member(
                    1,
                    "Sana Whitlock",
                    "sana@loom.example",
                    RoleName::Owner,
                    "Now",
                ),
                member(
                    2,
                    "Priya Lindholm",
                    "priya@loom.example",
                    RoleName::Admin,
                    "12 min ago",
                ),
                member(
                    3,
                    "Tomas Achebe",
                    "tomas@loom.example",
                    RoleName::Editor,
                    "Yesterday",
                ),
                member(
                    4,
                    "Wren Castile",
                    "wren@loom.example",
                    RoleName::Editor,
                    "Monday",
                ),
                member(
                    5,
                    "Oskar Bellamy",
                    "oskar@loom.example",
                    RoleName::Viewer,
                    "In November",
                ),
            ],
            invitations: vec![
                Invitation {
                    email: "lena@loom.example".to_string(),
                    role: RoleName::Editor,
                    sent: "Sent yesterday",
                    is_expired: false,
                },
                Invitation {
                    email: "noor@fieldnote.example".to_string(),
                    role: RoleName::Viewer,
                    sent: "Sent 3 weeks ago",
                    is_expired: true,
                },
            ],
            query: String::new(),
            filter: EVERYONE.to_string(),
            email: String::new(),
            role: RoleName::Editor,
            email_error: None,
            leaving: None,
            leaving_name: "",
            spoken: String::new(),
        }
    }

    pub fn shown(&self) -> Vec<Member> {
        let wanted = self.query.trim().to_lowercase();
        let members = self.members.iter();
        let shown = members.filter(|member| {
            let is_wanted_role = self.filter == EVERYONE || self.filter == member.role.label();
            is_wanted_role && member.says(&wanted)
        });
        shown.copied().collect()
    }

    pub fn clear_filters(&mut self) {
        self.query.clear();
        self.filter = EVERYONE.to_string();
    }

    pub fn seats_text(&self) -> String {
        let used = self.members.len() + self.invitations.len();
        format!("{used} of {SEATS} seats used")
    }

    fn has_free_seat(&self) -> bool {
        self.members.len() + self.invitations.len() < SEATS
    }

    fn owners(&self) -> usize {
        let members = self.members.iter();
        members
            .filter(|member| member.role == RoleName::Owner)
            .count()
    }

    pub fn is_last_owner(&self, member: &Member) -> bool {
        let is_owner = member.role == RoleName::Owner;
        is_owner && self.owners() == 1
    }

    pub fn change_role(&mut self, id: u32, role: RoleName) {
        let mut members = self.members.iter_mut();
        let Some(member) = members.find(|member| member.id == id) else {
            return;
        };
        member.role = role;
        self.spoken = format!("{} is now {}", member.name, role.label().to_lowercase());
    }

    pub fn change_email(&mut self, email: String) {
        self.email = email;
        self.email_error = None;
    }

    fn email_problem(&self, email: &str) -> Option<&'static str> {
        let is_member = self.members.iter().any(|member| member.email == email);
        let is_invited = self
            .invitations
            .iter()
            .any(|invitation| invitation.email == email);
        if !is_email(email) {
            return Some("Write an email such as ana@studio.example");
        }
        if is_member {
            return Some("This person is already a member");
        }
        if is_invited {
            return Some("This person already has an invitation");
        }
        if !self.has_free_seat() {
            return Some("Every seat is used, remove one first");
        }
        None
    }

    pub fn invite(&mut self) {
        let email = self.email.trim().to_lowercase();
        if let Some(problem) = self.email_problem(&email) {
            self.email_error = Some(problem.to_string());
            return;
        }
        self.spoken = format!("Invitation sent to {email}");
        self.email.clear();
        self.invitations.insert(
            0,
            Invitation {
                email,
                role: self.role,
                sent: "Sent just now",
                is_expired: false,
            },
        );
    }

    pub fn resend(&mut self, email: &str) {
        let mut invitations = self.invitations.iter_mut();
        let Some(invitation) = invitations.find(|invitation| invitation.email == email) else {
            return;
        };
        invitation.sent = "Sent just now";
        invitation.is_expired = false;
        self.spoken = format!("Invitation sent again to {email}");
    }

    pub fn revoke(&mut self, email: &str) {
        self.invitations
            .retain(|invitation| invitation.email != email);
        self.spoken = format!("Invitation of {email} withdrawn");
    }

    pub fn ask_to_remove(&mut self, member: &Member) {
        self.leaving = Some(member.id);
        self.leaving_name = member.name;
    }

    pub fn remove(&mut self) {
        let Some(id) = self.leaving.take() else {
            return;
        };
        self.members.retain(|member| member.id != id);
        self.spoken = format!("{} removed", self.leaving_name);
    }
}

impl Member {
    fn says(&self, wanted: &str) -> bool {
        let name = self.name.to_lowercase();
        name.contains(wanted) || self.email.contains(wanted)
    }
}

fn is_email(text: &str) -> bool {
    let Some((name, domain)) = text.split_once('@') else {
        return false;
    };
    let has_name = !name.is_empty();
    let has_dot = domain.contains('.');
    let has_space = text.contains(char::is_whitespace);
    let is_whole = has_name && has_dot;
    is_whole && !has_space
}

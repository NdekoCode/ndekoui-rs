pub const ORGANISATION_NAME: &str = "Mossbridge";

pub const WORK_MS: u64 = 900;

pub const PREVIEW_PASSWORD: &str = "Lantern2046";

pub const OWNER: &str = "Owner";

pub const ROLES: [&str; 3] = ["Admin", "Member", "Guest"];

pub const ALL_ROLES: &str = "All roles";

pub const ROLE_FILTERS: [&str; 5] = [ALL_ROLES, OWNER, "Admin", "Member", "Guest"];

pub const ALL_AREAS: &str = "All areas";

pub const AREA_FILTERS: [&str; 10] = [
    ALL_AREAS,
    "Profile",
    "Security",
    "Sessions",
    "Members",
    "Roles",
    "Domains",
    "Single sign-on",
    "API keys",
    "Account",
];

pub const SESSION_LENGTHS: [&str; 3] = ["One day", "One week", "One month"];

pub const KEY_SCOPES: [&str; 2] = ["Read only", "Read and write"];

pub const VERIFY_HOST: &str = "_mossbridge";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Profile,
    Security,
    Sessions,
    Members,
    Roles,
    Domains,
    SingleSignOn,
    Keys,
    Audit,
}

impl Section {
    pub fn key(self) -> &'static str {
        match self {
            Self::Profile => "profile",
            Self::Security => "security",
            Self::Sessions => "sessions",
            Self::Members => "members",
            Self::Roles => "roles",
            Self::Domains => "domains",
            Self::SingleSignOn => "single-sign-on",
            Self::Keys => "keys",
            Self::Audit => "audit",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Profile => "Profile",
            Self::Security => "Security",
            Self::Sessions => "Sessions",
            Self::Members => "Members",
            Self::Roles => "Roles",
            Self::Domains => "Domains",
            Self::SingleSignOn => "Single sign-on",
            Self::Keys => "API keys",
            Self::Audit => "Audit log",
        }
    }
}

pub struct NavGroup {
    pub label: &'static str,
    pub sections: &'static [Section],
}

pub static NAV_GROUPS: [NavGroup; 2] = [
    NavGroup {
        label: "Your account",
        sections: &[Section::Profile, Section::Security, Section::Sessions],
    },
    NavGroup {
        label: "Organisation",
        sections: &[
            Section::Members,
            Section::Roles,
            Section::Domains,
            Section::SingleSignOn,
            Section::Keys,
            Section::Audit,
        ],
    },
];

#[derive(Clone, PartialEq, Eq)]
pub struct Profile {
    pub name: String,
    pub email: String,
    pub title: String,
}

pub fn first_profile() -> Profile {
    Profile {
        name: "Odalys Pemberwick".to_string(),
        email: "odalys@mossbridge.example".to_string(),
        title: "Workshop lead".to_string(),
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Device {
    pub id: usize,
    pub name: &'static str,
    pub place: &'static str,
    pub seen: &'static str,
    pub is_phone: bool,
    pub is_current: bool,
}

pub fn first_devices() -> Vec<Device> {
    vec![
        Device {
            id: 0,
            name: "Laptop in the office",
            place: "Mossbridge",
            seen: "Active now",
            is_phone: false,
            is_current: true,
        },
        Device {
            id: 1,
            name: "Phone",
            place: "Mossbridge",
            seen: "Active 2 hours ago",
            is_phone: true,
            is_current: false,
        },
        Device {
            id: 2,
            name: "Workshop computer",
            place: "Elderquay",
            seen: "Active 3 days ago",
            is_phone: false,
            is_current: false,
        },
    ]
}

#[derive(Clone, PartialEq, Eq)]
pub struct Member {
    pub id: usize,
    pub name: String,
    pub email: String,
    pub role: String,
    pub is_pending: bool,
}

impl Member {
    fn seeded(id: usize, name: &str, email: &str, role: &str) -> Self {
        Self {
            id,
            name: name.to_string(),
            email: email.to_string(),
            role: role.to_string(),
            is_pending: false,
        }
    }

    pub fn invited(id: usize, email: &str, role: &str) -> Self {
        Self {
            id,
            name: email.to_string(),
            email: "Invitation sent".to_string(),
            role: role.to_string(),
            is_pending: true,
        }
    }
}

pub fn first_members() -> Vec<Member> {
    vec![
        Member::seeded(0, "Odalys Pemberwick", "odalys@mossbridge.example", OWNER),
        Member::seeded(1, "Corwin Ashdale", "corwin@mossbridge.example", "Admin"),
        Member::seeded(2, "Nerys Calloway", "nerys@mossbridge.example", "Member"),
        Member::seeded(3, "Tobiah Wrenfield", "tobiah@mossbridge.example", "Member"),
        Member::seeded(4, "Ilse Varnhagen", "ilse@elderquay.example", "Guest"),
    ]
}

pub fn member_of(members: &[Member], id: usize) -> Option<Member> {
    let found = members.iter().find(|member| member.id == id);
    found.cloned()
}

pub fn members_with_role(members: &[Member], id: usize, role: &str) -> Vec<Member> {
    let mut next = members.to_vec();
    let found = next.iter_mut().find(|member| member.id == id);
    if let Some(member) = found {
        member.role = role.to_string();
    }
    next
}

pub fn members_with_profile(members: &[Member], profile: &Profile) -> Vec<Member> {
    let mut next = members.to_vec();
    let found = next.iter_mut().find(|member| member.role == OWNER);
    if let Some(member) = found {
        member.name = profile.name.clone();
        member.email = profile.email.clone();
    }
    next
}

pub fn shown_members(members: &[Member], text: &str, role: &str) -> Vec<Member> {
    let needle = text.trim().to_lowercase();
    let matches = members.iter().filter(|member| {
        let name = member.name.to_lowercase();
        let email = member.email.to_lowercase();
        let is_any_role = role == ALL_ROLES;
        let has_role = is_any_role || member.role == role;
        let has_text = name.contains(&needle) || email.contains(&needle);
        has_role && has_text
    });
    matches.cloned().collect()
}

pub fn invite_problem_of(members: &[Member], email: &str) -> Option<String> {
    let address = email.trim();
    let is_known = members.iter().any(|member| {
        let has_email = member.email.eq_ignore_ascii_case(address);
        let has_name = member.name.eq_ignore_ascii_case(address);
        has_email || has_name
    });
    is_known.then(|| "This person is already here".to_string())
}

pub fn role_count_of(members: &[Member], role: &str) -> usize {
    let holders = members.iter().filter(|member| member.role == role);
    holders.count()
}

pub fn people_line_of(count: usize) -> String {
    match count {
        0 => "Nobody has this role".to_string(),
        1 => "1 person has this role".to_string(),
        _ => format!("{count} people have this role"),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Permission {
    pub id: &'static str,
    pub label: &'static str,
    pub line: &'static str,
}

pub static PERMISSIONS: [Permission; 5] = [
    Permission {
        id: "projects",
        label: "Edit projects",
        line: "Create, change and archive any project.",
    },
    Permission {
        id: "people",
        label: "Invite people",
        line: "Send invitations and remove members.",
    },
    Permission {
        id: "exports",
        label: "Export data",
        line: "Download projects and their history.",
    },
    Permission {
        id: "keys",
        label: "Manage API keys",
        line: "Create and revoke keys for the organisation.",
    },
    Permission {
        id: "billing",
        label: "See billing",
        line: "Read invoices and change the plan.",
    },
];

#[derive(Clone, PartialEq, Eq)]
pub struct Grant {
    pub role: String,
    pub permission: &'static str,
}

fn grant_of(role: &str, permission: &'static str) -> Grant {
    Grant {
        role: role.to_string(),
        permission,
    }
}

pub fn first_grants() -> Vec<Grant> {
    vec![
        grant_of("Admin", "projects"),
        grant_of("Admin", "people"),
        grant_of("Admin", "exports"),
        grant_of("Admin", "keys"),
        grant_of("Member", "projects"),
        grant_of("Member", "exports"),
    ]
}

pub fn is_granted(grants: &[Grant], role: &str, permission: &str) -> bool {
    if role == OWNER {
        return true;
    }
    let mut grants = grants.iter();
    grants.any(|grant| {
        let is_role = grant.role == role;
        let is_permission = grant.permission == permission;
        is_role && is_permission
    })
}

pub fn toggled_grants(grants: &[Grant], role: &str, permission: &'static str) -> Vec<Grant> {
    let toggled = grant_of(role, permission);
    let mut next = grants.to_vec();
    let position = next.iter().position(|grant| *grant == toggled);
    match position {
        Some(index) => {
            next.remove(index);
        }
        None => next.push(toggled),
    }
    next
}

#[derive(Clone, PartialEq, Eq)]
pub struct Domain {
    pub id: usize,
    pub name: String,
    pub checks: usize,
    pub is_verified: bool,
}

pub fn first_domains() -> Vec<Domain> {
    vec![
        Domain {
            id: 0,
            name: "mossbridge.example".to_string(),
            checks: 1,
            is_verified: true,
        },
        Domain {
            id: 1,
            name: "mossbridge-lab.example".to_string(),
            checks: 1,
            is_verified: false,
        },
    ]
}

pub fn domains_after_check(domains: &[Domain], id: usize) -> Vec<Domain> {
    let mut next = domains.to_vec();
    let found = next.iter_mut().find(|domain| domain.id == id);
    if let Some(domain) = found {
        domain.is_verified = domain.checks > 0;
        domain.checks += 1;
    }
    next
}

pub fn domain_of(domains: &[Domain], id: usize) -> Option<Domain> {
    let found = domains.iter().find(|domain| domain.id == id);
    found.cloned()
}

pub fn has_verified(domains: &[Domain]) -> bool {
    domains.iter().any(|domain| domain.is_verified)
}

pub fn record_of(id: usize) -> String {
    let number = 5200 + id * 37;
    format!("mossbridge-check-{number}")
}

pub fn clean_domain(text: &str) -> String {
    text.trim().to_lowercase()
}

pub fn domain_problem_of(domains: &[Domain], text: &str) -> Option<String> {
    let name = clean_domain(text);
    if name.is_empty() {
        return Some("Enter a domain".to_string());
    }
    let has_dot = name.contains('.');
    let has_bad_edge = name.starts_with('.') || name.ends_with('.');
    let has_bad_letter = name.contains(['@', '/', ' ', ':']);
    let is_shaped = has_dot && !has_bad_edge && !has_bad_letter;
    if !is_shaped {
        return Some("Write it like company.example".to_string());
    }
    let is_known = domains.iter().any(|domain| domain.name == name);
    is_known.then(|| "This domain is already in the list".to_string())
}

pub fn address_problem_of(text: &str) -> Option<String> {
    let address = text.trim();
    if address.is_empty() {
        return Some("Enter the sign-in address".to_string());
    }
    let is_secure = address.starts_with("https://");
    let has_host = address.len() > "https://".len();
    if is_secure && has_host {
        return None;
    }
    Some("The address starts with https://".to_string())
}

#[derive(Clone, PartialEq, Eq)]
pub struct ApiKey {
    pub id: usize,
    pub name: String,
    pub scope: String,
    pub created: String,
}

pub fn first_keys() -> Vec<ApiKey> {
    vec![
        ApiKey {
            id: 0,
            name: "Stock counter".to_string(),
            scope: "Read only".to_string(),
            created: "Created on 3 February".to_string(),
        },
        ApiKey {
            id: 1,
            name: "Nightly backup".to_string(),
            scope: "Read and write".to_string(),
            created: "Created on 19 April".to_string(),
        },
    ]
}

pub fn key_of(keys: &[ApiKey], id: usize) -> Option<ApiKey> {
    let found = keys.iter().find(|key| key.id == id);
    found.cloned()
}

pub fn secret_of(id: usize) -> String {
    let number = 7100 + id * 53;
    format!("preview-key-not-real-{number}")
}

pub fn tail_of(id: usize) -> String {
    let number = 7100 + id * 53;
    format!("ends in {number}")
}

#[derive(Clone, PartialEq, Eq)]
pub struct LogLine {
    pub id: usize,
    pub area: String,
    pub who: String,
    pub text: String,
    pub when: &'static str,
}

fn past_line(id: usize, area: &str, who: &str, text: &str, when: &'static str) -> LogLine {
    LogLine {
        id,
        area: area.to_string(),
        who: who.to_string(),
        text: text.to_string(),
        when,
    }
}

pub fn first_log() -> Vec<LogLine> {
    vec![
        past_line(
            3,
            "Members",
            "Corwin Ashdale",
            "Changed the role of Ilse Varnhagen to Guest",
            "Yesterday",
        ),
        past_line(
            2,
            "Domains",
            "Odalys Pemberwick",
            "Verified mossbridge.example",
            "2 May",
        ),
        past_line(
            1,
            "API keys",
            "Corwin Ashdale",
            "Created the key Nightly backup",
            "19 April",
        ),
        past_line(
            0,
            "Security",
            "Odalys Pemberwick",
            "Changed the password",
            "4 March",
        ),
    ]
}

pub fn shown_log(log: &[LogLine], text: &str, area: &str) -> Vec<LogLine> {
    let needle = text.trim().to_lowercase();
    let matches = log.iter().filter(|line| {
        let content = line.text.to_lowercase();
        let who = line.who.to_lowercase();
        let is_any_area = area == ALL_AREAS;
        let has_area = is_any_area || line.area == area;
        let has_text = content.contains(&needle) || who.contains(&needle);
        has_area && has_text
    });
    matches.cloned().collect()
}

pub fn log_count_of(count: usize) -> String {
    match count {
        1 => "1 event".to_string(),
        _ => format!("{count} events"),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    TwoStepOff,
    SignOutOthers,
    RemoveMember(usize),
    RemoveDomain(usize),
    RevokeKey(usize),
    SingleSignOnOff,
}

impl Ask {
    pub fn title(self) -> &'static str {
        match self {
            Self::TwoStepOff => "Turn off two-step sign-in?",
            Self::SignOutOthers => "Sign out everywhere else?",
            Self::RemoveMember(_) => "Remove this person?",
            Self::RemoveDomain(_) => "Remove this domain?",
            Self::RevokeKey(_) => "Revoke this key?",
            Self::SingleSignOnOff => "Turn off single sign-on?",
        }
    }

    pub fn line(self) -> &'static str {
        match self {
            Self::TwoStepOff => "Your password alone will open this account.",
            Self::SignOutOthers => "This device stays signed in. The others ask for your password.",
            Self::RemoveMember(_) => {
                "They lose access at once. What they made stays in the organisation."
            }
            Self::RemoveDomain(_) => "Single sign-on turns off if no verified domain is left.",
            Self::RevokeKey(_) => "Anything that uses it stops working at once.",
            Self::SingleSignOnOff => "People sign in with their own password again.",
        }
    }

    pub fn action(self) -> &'static str {
        match self {
            Self::TwoStepOff | Self::SingleSignOnOff => "Turn off",
            Self::SignOutOthers => "Sign out the others",
            Self::RemoveMember(_) => "Remove the person",
            Self::RemoveDomain(_) => "Remove the domain",
            Self::RevokeKey(_) => "Revoke the key",
        }
    }
}

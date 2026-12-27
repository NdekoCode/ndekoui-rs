pub const PRODUCT_NAME: &str = "Ashgrove";

pub const ADDRESS_HOST: &str = "ashgrove.example";

pub const INVITE_CODE: &str = "ASH-4417";

pub const CHECK_MS: u64 = 900;

pub const TASK_MS: u64 = 750;

pub const SIZES: [&str; 4] = ["Just me", "2 to 10", "11 to 50", "Over 50"];

pub const ROLES: [&str; 3] = ["Admin", "Member", "Guest"];

pub const DEFAULT_ROLE: &str = "Member";

pub const INVITE_LIMIT: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Choice,
    Details,
    Invite,
    Plan,
    Code,
    Organisation,
    Preparing,
    Done,
}

impl Step {
    pub fn key(self) -> &'static str {
        match self {
            Self::Choice => "choice",
            Self::Details => "details",
            Self::Invite => "invite",
            Self::Plan => "plan",
            Self::Code => "code",
            Self::Organisation => "organisation",
            Self::Preparing => "preparing",
            Self::Done => "done",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Way {
    Create,
    Join,
}

const CREATE_STAGES: [&str; 5] = [
    "Create or join",
    "Organisation",
    "People",
    "Plan",
    "Workspace",
];

const JOIN_STAGES: [&str; 4] = ["Create or join", "Invitation", "Organisation", "Workspace"];

pub fn stages_of(way: Way) -> &'static [&'static str] {
    match way {
        Way::Create => &CREATE_STAGES,
        Way::Join => &JOIN_STAGES,
    }
}

pub fn stage_index_of(step: Step, way: Way) -> usize {
    let last = stages_of(way).len() - 1;
    match step {
        Step::Choice => 0,
        Step::Details | Step::Code => 1,
        Step::Invite | Step::Organisation => 2,
        Step::Plan => 3,
        Step::Preparing => last,
        Step::Done => last + 1,
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Invite {
    pub id: usize,
    pub email: String,
    pub role: String,
    pub error: Option<String>,
}

impl Invite {
    pub fn blank(id: usize) -> Self {
        Self {
            id,
            email: String::new(),
            role: DEFAULT_ROLE.to_string(),
            error: None,
        }
    }
}

pub fn first_invites() -> Vec<Invite> {
    vec![Invite::blank(0), Invite::blank(1)]
}

pub fn filled_count_of(invites: &[Invite]) -> usize {
    let filled = invites
        .iter()
        .filter(|invite| !invite.email.trim().is_empty());
    filled.count()
}

pub fn invites_label_of(count: usize) -> String {
    match count {
        0 => "Continue without inviting".to_string(),
        1 => "Invite 1 person".to_string(),
        _ => format!("Invite {count} people"),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Plan {
    pub id: &'static str,
    pub name: &'static str,
    pub line: &'static str,
    pub monthly: usize,
    pub yearly: usize,
    pub features: [&'static str; 3],
}

pub static PLANS: [Plan; 2] = [
    Plan {
        id: "seed",
        name: "Seed",
        line: "For trying things out together.",
        monthly: 0,
        yearly: 0,
        features: ["Three projects", "Thirty days of history", "Email help"],
    },
    Plan {
        id: "grove",
        name: "Grove",
        line: "For a team that works here every day.",
        monthly: 12,
        yearly: 10,
        features: [
            "Projects without a limit",
            "Full history",
            "Roles and single sign-on",
        ],
    },
];

pub fn plan_of(id: &str) -> &'static Plan {
    let found = PLANS.iter().find(|plan| plan.id == id);
    found.unwrap_or(&PLANS[0])
}

pub fn price_of(plan: &Plan, is_yearly: bool) -> usize {
    if is_yearly {
        return plan.yearly;
    }
    plan.monthly
}

pub fn bill_line_of(plan: &Plan, is_yearly: bool, people: usize) -> String {
    let price = price_of(plan, is_yearly);
    if price == 0 {
        return "Nothing to pay".to_string();
    }
    let month = price * people;
    if is_yearly {
        let year = month * 12;
        return format!("${year} a year for {people}");
    }
    format!("${month} a month for {people}")
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Organisation {
    pub name: &'static str,
    pub line: &'static str,
    pub invited_by: &'static str,
    pub members: [&'static str; 4],
}

pub static ORGANISATION: Organisation = Organisation {
    name: "Tidewater Studio",
    line: "Boat interiors, eleven people",
    invited_by: "Maren Tolliver",
    members: [
        "Maren Tolliver",
        "Bram Okeley",
        "Ines Hallorand",
        "Piet Lomanck",
    ],
};

const CREATE_TASKS: [&str; 4] = [
    "Reserve your address",
    "Send the invitations",
    "Set up roles",
    "Open the first project",
];

const JOIN_TASKS: [&str; 3] = [
    "Accept the invitation",
    "Load the projects you can see",
    "Tell the team you are here",
];

pub fn tasks_of(way: Way) -> &'static [&'static str] {
    match way {
        Way::Create => &CREATE_TASKS,
        Way::Join => &JOIN_TASKS,
    }
}

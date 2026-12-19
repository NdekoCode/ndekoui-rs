use crate::components::lib::brand_logos::BrandSlug;

pub type StepId = &'static str;

pub struct WizardStep {
    pub id: StepId,
    /// The name of the step in the stepper.
    pub label: &'static str,
    /// The heading of the step, which takes the focus when the step shows.
    pub title: &'static str,
    pub lead: &'static str,
    /// An optional step can be skipped.
    pub is_optional: bool,
}

pub const STEPS: &[WizardStep] = &[
    WizardStep {
        id: "workspace",
        label: "Workspace",
        title: "Name your workspace",
        lead: "Your team finds it under this name and this address",
        is_optional: false,
    },
    WizardStep {
        id: "source",
        label: "Data source",
        title: "Connect a data source",
        lead: "Agents read from it. You can connect more later",
        is_optional: true,
    },
    WizardStep {
        id: "team",
        label: "Team",
        title: "Invite your team",
        lead: "Each address gets an email with a link to join",
        is_optional: true,
    },
    WizardStep {
        id: "review",
        label: "Review",
        title: "Review and create",
        lead: "Nothing is created until you press the button",
        is_optional: false,
    },
];

const FALLBACK_STEP: &WizardStep = &STEPS[0];

pub fn step_of(id: StepId) -> &'static WizardStep {
    let step = STEPS.iter().find(|candidate| candidate.id == id);
    step.unwrap_or(FALLBACK_STEP)
}

pub fn index_of_step(id: StepId) -> usize {
    let index = STEPS.iter().position(|candidate| candidate.id == id);
    index.unwrap_or_default()
}

pub type SourceId = &'static str;

pub struct Source {
    pub id: SourceId,
    pub name: &'static str,
    pub kind: &'static str,
    pub brand: BrandSlug,
}

/// Known products, under their own name and mark. Nothing else is said
/// about them.
pub const SOURCES: &[Source] = &[
    Source {
        id: "postgresql",
        name: "PostgreSQL",
        kind: "Database",
        brand: BrandSlug::PostgreSql,
    },
    Source {
        id: "supabase",
        name: "Supabase",
        kind: "Database",
        brand: BrandSlug::Supabase,
    },
    Source {
        id: "airtable",
        name: "Airtable",
        kind: "Tables",
        brand: BrandSlug::Airtable,
    },
    Source {
        id: "hubspot",
        name: "HubSpot",
        kind: "CRM",
        brand: BrandSlug::HubSpot,
    },
];

pub fn source_of(id: Option<SourceId>) -> Option<&'static Source> {
    let id = id?;
    SOURCES.iter().find(|candidate| candidate.id == id)
}

pub type RoleId = &'static str;

pub struct Role {
    pub value: RoleId,
    pub label: &'static str,
}

pub const ROLES: &[Role] = &[
    Role {
        value: "member",
        label: "Member",
    },
    Role {
        value: "admin",
        label: "Admin",
    },
    Role {
        value: "viewer",
        label: "Viewer",
    },
];

pub fn role_label_of(id: RoleId) -> &'static str {
    let role = ROLES.iter().find(|candidate| candidate.value == id);
    let Some(role) = role else {
        return "";
    };
    role.label
}

/// The address a workspace is reached at, before its own part. An invented
/// host.
pub const URL_PREFIX: &str = "app.example/";

#[derive(Clone, PartialEq)]
pub struct Fields {
    pub name: String,
    pub slug: String,
    /// Once a person types the address themselves, it stops following the
    /// name.
    pub is_slug_edited: bool,
    pub source: Option<SourceId>,
    pub connection: String,
    pub invites: Vec<String>,
    /// What the address box holds before it becomes a chip.
    pub invite_draft: String,
    pub role: RoleId,
}

pub fn empty_fields() -> Fields {
    Fields {
        name: String::new(),
        slug: String::new(),
        is_slug_edited: false,
        source: None,
        connection: String::from("Production"),
        invites: Vec::new(),
        invite_draft: String::new(),
        role: "member",
    }
}

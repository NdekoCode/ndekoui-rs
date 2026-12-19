/// The name of an invented workspace on its first day.
pub const WORKSPACE_NAME: &str = "Solway Books";

pub type StepId = &'static str;

#[derive(PartialEq)]
pub struct SetupStep {
    pub id: StepId,
    pub title: &'static str,
    pub detail: &'static str,
    /// What the button of the step says. A step that is done from the start
    /// has none.
    pub action: Option<&'static str>,
    /// A short how-to, for the steps that need one.
    pub how_to: Option<&'static [&'static str]>,
}

pub const STEPS: &[SetupStep] = &[
    SetupStep {
        id: "workspace",
        title: "Create your workspace",
        detail: "Solway Books was created when you signed up",
        action: None,
        how_to: None,
    },
    SetupStep {
        id: "invite",
        title: "Invite a teammate",
        detail: "Agents are easier to trust when someone else reads their work",
        action: Some("Invite teammates"),
        how_to: Some(&[
            "Open Members from the sidebar",
            "Add an address and pick a role",
            "They join from the link in their email",
        ]),
    },
    SetupStep {
        id: "source",
        title: "Connect a data source",
        detail: "An agent reads from the tools you connect. One is enough to start",
        action: Some("Connect a source"),
        how_to: Some(&[
            "Pick a tool under Integrations",
            "Sign in to it and choose what to share",
            "The first sync runs in the background",
        ]),
    },
    SetupStep {
        id: "agent",
        title: "Create your first agent",
        detail: "Give it a name and one job, said in a sentence",
        action: Some("Create an agent"),
        how_to: None,
    },
    SetupStep {
        id: "run",
        title: "Run it once",
        detail: "Watch the first run and approve what it asks for",
        action: Some("Start a run"),
        how_to: Some(&[
            "Open the agent and press Run",
            "Approve or deny each request it makes",
            "Read the result, then let it run on its own",
        ]),
    },
];

/// The steps that are behind a person who has just signed up.
pub const DONE_AT_FIRST: &[StepId] = &["workspace"];

pub fn step_of(id: StepId) -> &'static SetupStep {
    let found = STEPS.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&STEPS[0])
}

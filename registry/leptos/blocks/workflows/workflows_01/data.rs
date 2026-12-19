use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::brand_logos::BrandSlug;

pub const WORKFLOW_NAME: &str = "Signup routing";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StepKind {
    Trigger,
    Agent,
    Tool,
    Condition,
}

pub fn kind_word_of(kind: StepKind) -> &'static str {
    match kind {
        StepKind::Trigger => "Trigger",
        StepKind::Agent => "Agent",
        StepKind::Tool => "Tool",
        StepKind::Condition => "Condition",
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OutputId {
    Next,
    Yes,
    No,
}

pub const OUTPUT_IDS: [OutputId; 3] = [OutputId::Next, OutputId::Yes, OutputId::No];

impl OutputId {
    /// The output as ndekoui writes it, for `data-port` and the ids of wires and labels.
    pub fn key(self) -> &'static str {
        match self {
            Self::Next => "next",
            Self::Yes => "yes",
            Self::No => "no",
        }
    }
}

pub fn output_word_of(output: OutputId) -> &'static str {
    match output {
        OutputId::Next => "Next",
        OutputId::Yes => "Yes",
        OutputId::No => "No",
    }
}

/// The output a `data-port` names, or None for anything else.
pub fn output_of(key: &str) -> Option<OutputId> {
    OUTPUT_IDS
        .into_iter()
        .find(|candidate| candidate.key() == key)
}

/// A condition leaves by Yes or by No. Every other step has one way out.
pub fn outputs_of(kind: StepKind) -> &'static [OutputId] {
    if kind == StepKind::Condition {
        return &[OutputId::Yes, OutputId::No];
    }
    &[OutputId::Next]
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FieldId {
    Source,
    Event,
    Model,
    Instructions,
    App,
    Action,
    Rule,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Control {
    Text,
    Textarea,
    Select,
}

pub struct Choice {
    pub value: &'static str,
    pub label: &'static str,
    pub brand: Option<BrandSlug>,
}

/// How a field looks and what it says while it is empty.
pub struct FieldLook {
    pub label: &'static str,
    pub control: Control,
    pub placeholder: &'static str,
    /// The choices of a select. A text field has none.
    pub choices: &'static [Choice],
    /// Said under the field and on the step while the field is empty: a workflow cannot be
    /// published without it.
    pub missing_line: &'static str,
}

pub struct FieldSpec {
    pub id: FieldId,
    pub look: FieldLook,
}

static SOURCES: [Choice; 3] = [
    Choice {
        value: "stripe",
        label: "Stripe",
        brand: Some(BrandSlug::Stripe),
    },
    Choice {
        value: "hubspot",
        label: "HubSpot",
        brand: Some(BrandSlug::HubSpot),
    },
    Choice {
        value: "intercom",
        label: "Intercom",
        brand: Some(BrandSlug::Intercom),
    },
];

static EVENTS: [Choice; 3] = [
    Choice {
        value: "Account created",
        label: "Account created",
        brand: None,
    },
    Choice {
        value: "Plan changed",
        label: "Plan changed",
        brand: None,
    },
    Choice {
        value: "Trial ended",
        label: "Trial ended",
        brand: None,
    },
];

static MODELS: [Choice; 4] = [
    Choice {
        value: "claude",
        label: "Claude",
        brand: Some(BrandSlug::Claude),
    },
    Choice {
        value: "openai",
        label: "ChatGPT",
        brand: Some(BrandSlug::OpenAi),
    },
    Choice {
        value: "gemini",
        label: "Gemini",
        brand: Some(BrandSlug::Gemini),
    },
    Choice {
        value: "mistral",
        label: "Mistral",
        brand: Some(BrandSlug::Mistral),
    },
];

static APPS: [Choice; 4] = [
    Choice {
        value: "hubspot",
        label: "HubSpot",
        brand: Some(BrandSlug::HubSpot),
    },
    Choice {
        value: "gmail",
        label: "Gmail",
        brand: Some(BrandSlug::Gmail),
    },
    Choice {
        value: "linear",
        label: "Linear",
        brand: Some(BrandSlug::Linear),
    },
    Choice {
        value: "notion",
        label: "Notion",
        brand: Some(BrandSlug::Notion),
    },
];

static TRIGGER_FIELDS: [FieldSpec; 2] = [
    FieldSpec {
        id: FieldId::Source,
        look: FieldLook {
            label: "Source",
            control: Control::Select,
            placeholder: "Choose a source",
            choices: &SOURCES,
            missing_line: "Choose where the workflow starts",
        },
    },
    FieldSpec {
        id: FieldId::Event,
        look: FieldLook {
            label: "Event",
            control: Control::Select,
            placeholder: "Choose an event",
            choices: &EVENTS,
            missing_line: "Choose the event that starts it",
        },
    },
];

static AGENT_FIELDS: [FieldSpec; 2] = [
    FieldSpec {
        id: FieldId::Model,
        look: FieldLook {
            label: "Model",
            control: Control::Select,
            placeholder: "Choose a model",
            choices: &MODELS,
            missing_line: "Choose a model",
        },
    },
    FieldSpec {
        id: FieldId::Instructions,
        look: FieldLook {
            label: "Instructions",
            control: Control::Textarea,
            placeholder: "What should the agent do?",
            choices: &[],
            missing_line: "Tell the agent what to do",
        },
    },
];

static TOOL_FIELDS: [FieldSpec; 2] = [
    FieldSpec {
        id: FieldId::App,
        look: FieldLook {
            label: "App",
            control: Control::Select,
            placeholder: "Choose an app",
            choices: &APPS,
            missing_line: "Choose the app to act in",
        },
    },
    FieldSpec {
        id: FieldId::Action,
        look: FieldLook {
            label: "Action",
            control: Control::Text,
            placeholder: "Create a deal",
            choices: &[],
            missing_line: "Say what the tool does",
        },
    },
];

static CONDITION_FIELDS: [FieldSpec; 1] = [FieldSpec {
    id: FieldId::Rule,
    look: FieldLook {
        label: "Rule",
        control: Control::Text,
        placeholder: "seats is 20 or more",
        choices: &[],
        missing_line: "Write the rule to check",
    },
}];

pub fn fields_of(kind: StepKind) -> &'static [FieldSpec] {
    match kind {
        StepKind::Trigger => &TRIGGER_FIELDS,
        StepKind::Agent => &AGENT_FIELDS,
        StepKind::Tool => &TOOL_FIELDS,
        StepKind::Condition => &CONDITION_FIELDS,
    }
}

#[derive(Clone, PartialEq)]
pub struct Step {
    /// One of the five steps of the sample: no action makes a new one.
    pub id: &'static str,
    pub kind: StepKind,
    pub name: String,
    /// Its place along the flow and across it, in grid units. The layout turns them into pixels.
    pub level: i32,
    pub lane: i32,
    /// The colour of an agent, kept when the step is renamed.
    pub series: Option<SeriesSlot>,
    /// What each field holds. A field missing here is empty.
    pub values: Vec<(FieldId, String)>,
}

impl Step {
    pub fn value_of(&self, field: FieldId) -> &str {
        let found = self.values.iter().find(|(id, _)| *id == field);
        let Some((_, value)) = found else {
            return "";
        };
        value
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Connection {
    pub from: &'static str,
    pub output: OutputId,
    pub to: &'static str,
}

fn values_of(entries: &[(FieldId, &str)]) -> Vec<(FieldId, String)> {
    let values = entries.iter().map(|(id, value)| (*id, value.to_string()));
    values.collect()
}

/// An invented workflow. The agent has no instructions yet and nothing leaves the No output: the
/// three problems the builder counts when it opens.
pub fn initial_steps() -> Vec<Step> {
    vec![
        Step {
            id: "signup",
            kind: StepKind::Trigger,
            name: "New signup".to_string(),
            level: 0,
            lane: 2,
            series: None,
            values: values_of(&[
                (FieldId::Source, "stripe"),
                (FieldId::Event, "Account created"),
            ]),
        },
        Step {
            id: "enrich",
            kind: StepKind::Agent,
            name: "Enrich the account".to_string(),
            level: 12,
            lane: 2,
            series: Some(SeriesSlot::Two),
            values: values_of(&[(FieldId::Model, "claude"), (FieldId::Instructions, "")]),
        },
        Step {
            id: "size",
            kind: StepKind::Condition,
            name: "Team of 20 or more?".to_string(),
            level: 24,
            lane: 2,
            series: None,
            values: values_of(&[(FieldId::Rule, "seats is 20 or more")]),
        },
        Step {
            id: "deal",
            kind: StepKind::Tool,
            name: "Create a deal".to_string(),
            level: 38,
            lane: -1,
            series: None,
            values: values_of(&[
                (FieldId::App, "hubspot"),
                (FieldId::Action, "Create a deal in Inbound"),
            ]),
        },
        Step {
            id: "welcome",
            kind: StepKind::Tool,
            name: "Send the welcome".to_string(),
            level: 38,
            lane: 5,
            series: None,
            values: values_of(&[
                (FieldId::App, "gmail"),
                (FieldId::Action, "Send the Welcome template"),
            ]),
        },
    ]
}

pub const CONNECTIONS: [Connection; 3] = [
    Connection {
        from: "signup",
        output: OutputId::Next,
        to: "enrich",
    },
    Connection {
        from: "enrich",
        output: OutputId::Next,
        to: "size",
    },
    Connection {
        from: "size",
        output: OutputId::Yes,
        to: "deal",
    },
];

/// What the demonstration types into the agent that has no instructions.
pub const DEMO_INSTRUCTIONS: &str = "Look up the company and count its seats";

pub fn choice_of(look: &FieldLook, value: &str) -> Option<&'static Choice> {
    look.choices.iter().find(|choice| choice.value == value)
}

/// A step whose name was cleared still has to be called something on the canvas and in a sentence.
pub fn shown_name_of(step: &Step) -> &str {
    let name = step.name.trim();
    if name.is_empty() {
        return "Unnamed step";
    }
    name
}

use std::collections::BTreeMap;

use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::brand_logos::BrandSlug;

use super::model::{
    AgentSetup, AgentStep, ApprovalSetup, ApprovalStep, BranchOutput, BranchStep, Creativity,
    LoopRounds, ModelId, OutputStep, PersonId, Step, TimeoutHours, TimeoutRule, ToolId, ToolSetup,
    ToolStep, TriggerStep, WaitDuration, Workflow,
};
use super::tools::SUPPORT_MAILBOX;

pub struct Brand {
    pub name: &'static str,
}

/// The invented company the workflow belongs to.
pub const BRAND: Brand = Brand { name: "Alderbank" };

pub struct Person {
    pub id: PersonId,
    pub name: &'static str,
    pub role: &'static str,
}

/// Invented people of an invented shop: the ones a step can ask before it goes on.
pub static PEOPLE: [Person; 3] = [
    Person {
        id: PersonId::Maren,
        name: "Maren Solberg",
        role: "Support lead",
    },
    Person {
        id: PersonId::Idris,
        name: "Idris Achebe",
        role: "Finance",
    },
    Person {
        id: PersonId::Lotte,
        name: "Lotte Verhoeven",
        role: "Store manager",
    },
];

pub fn person_of(id: PersonId) -> &'static Person {
    let person = PEOPLE.iter().find(|candidate| candidate.id == id);
    person.unwrap_or(&PEOPLE[0])
}

pub struct Model {
    pub id: ModelId,
    pub name: &'static str,
    pub brand: BrandSlug,
}

pub static MODELS: [Model; 4] = [
    Model {
        id: ModelId::ClaudeHaiku,
        name: "Claude Haiku",
        brand: BrandSlug::Claude,
    },
    Model {
        id: ModelId::ClaudeSonnet,
        name: "Claude Sonnet",
        brand: BrandSlug::Claude,
    },
    Model {
        id: ModelId::GptMini,
        name: "GPT mini",
        brand: BrandSlug::OpenAi,
    },
    Model {
        id: ModelId::GeminiFlash,
        name: "Gemini Flash",
        brand: BrandSlug::Gemini,
    },
];

pub fn model_of(id: ModelId) -> &'static Model {
    let model = MODELS.iter().find(|candidate| candidate.id == id);
    model.unwrap_or(&MODELS[0])
}

#[derive(Clone, Copy)]
pub struct Choice<Value> {
    pub value: Value,
    pub label: &'static str,
}

pub static CREATIVITIES: [Choice<Creativity>; 3] = [
    Choice {
        value: Creativity::Precise,
        label: "Precise",
    },
    Choice {
        value: Creativity::Balanced,
        label: "Balanced",
    },
    Choice {
        value: Creativity::Creative,
        label: "Creative",
    },
];

pub static TIMEOUTS: [Choice<TimeoutHours>; 3] = [
    Choice {
        value: TimeoutHours::One,
        label: "After 1 hour",
    },
    Choice {
        value: TimeoutHours::Four,
        label: "After 4 hours",
    },
    Choice {
        value: TimeoutHours::TwentyFour,
        label: "After 1 day",
    },
];

pub static TIMEOUT_RULES: [Choice<TimeoutRule>; 3] = [
    Choice {
        value: TimeoutRule::Deny,
        label: "Deny and tell the customer",
    },
    Choice {
        value: TimeoutRule::Wait,
        label: "Keep waiting",
    },
    Choice {
        value: TimeoutRule::Escalate,
        label: "Ask the next person",
    },
];

pub static WAITS: [Choice<WaitDuration>; 3] = [
    Choice {
        value: WaitDuration::FiveMinutes,
        label: "5 minutes",
    },
    Choice {
        value: WaitDuration::OneHour,
        label: "1 hour",
    },
    Choice {
        value: WaitDuration::OneDay,
        label: "1 day",
    },
];

pub static ROUNDS: [Choice<LoopRounds>; 3] = [
    Choice {
        value: LoopRounds::Two,
        label: "2 times",
    },
    Choice {
        value: LoopRounds::Three,
        label: "3 times",
    },
    Choice {
        value: LoopRounds::Five,
        label: "5 times",
    },
];

fn values_of_pairs(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    let mut values = BTreeMap::new();
    for (key, value) in pairs {
        values.insert(key.to_string(), value.to_string());
    }
    values
}

fn tool_setup(tool_id: ToolId, action_id: &str, pairs: &[(&str, &str)]) -> ToolSetup {
    ToolSetup {
        tool_id,
        action_id: action_id.to_string(),
        values: values_of_pairs(pairs),
    }
}

fn tool_step(id: &str, name: &str, tool: ToolSetup) -> Step {
    let step = ToolStep {
        id: id.to_string(),
        name: name.to_string(),
        tool,
    };
    Step::Tool(step)
}

fn agent_step(id: &str, name: &str, series: SeriesSlot, agent: AgentSetup) -> Step {
    let step = AgentStep {
        id: id.to_string(),
        name: name.to_string(),
        seed: name.to_string(),
        series,
        agent,
    };
    Step::Agent(step)
}

fn output_of(id: &str, label: &str, steps: Vec<Step>) -> BranchOutput {
    BranchOutput {
        id: id.to_string(),
        label: label.to_string(),
        steps,
    }
}

fn classify_setup() -> AgentSetup {
    AgentSetup {
        instructions: "Read the email. Say whether it is about a refund, a delivery or something else, and pull out the order number.".to_string(),
        model_id: ModelId::ClaudeHaiku,
        creativity: Creativity::Precise,
        streams: false,
        remembers: false,
        retries: true,
        output_name: "topic".to_string(),
        output_parts: vec!["label".to_string(), "order".to_string()],
    }
}

fn write_setup() -> AgentSetup {
    AgentSetup {
        instructions: "Write a short, warm reply that answers the question with what the branch found. Sign as the Alderbank team.".to_string(),
        model_id: ModelId::ClaudeSonnet,
        creativity: Creativity::Balanced,
        streams: true,
        remembers: true,
        retries: true,
        output_name: "reply".to_string(),
        output_parts: Vec::new(),
    }
}

fn refund_steps() -> Vec<Step> {
    let find_setup = tool_setup(
        ToolId::Stripe,
        "find-payment",
        &[("order", "{{topic.order}}")],
    );
    let approval = ApprovalSetup {
        approver_id: PersonId::Maren,
        timeout_hours: TimeoutHours::Four,
        on_timeout: TimeoutRule::Deny,
    };
    let ask = ApprovalStep {
        id: "ask".to_string(),
        name: "Ask before refunding".to_string(),
        approval,
    };
    let issue_pairs = [("payment", "{{order.id}}"), ("amount", "{{order.total}}")];
    let issue_setup = tool_setup(ToolId::Stripe, "refund", &issue_pairs);
    vec![
        tool_step("find", "Find the order", find_setup),
        Step::Approval(ask),
        tool_step("issue", "Issue the refund", issue_setup),
    ]
}

fn route_step() -> Step {
    let track_setup = tool_setup(
        ToolId::Calder,
        "track-parcel",
        &[("order", "{{topic.order}}")],
    );
    let open_pairs = [("team", "Support"), ("title", "{{email.subject}}")];
    let open_setup = tool_setup(ToolId::Linear, "open-issue", &open_pairs);
    let outputs = vec![
        output_of("refund", "Refund", refund_steps()),
        output_of(
            "delivery",
            "Delivery",
            vec![tool_step("track", "Track the parcel", track_setup)],
        ),
        output_of(
            "other",
            "Other",
            vec![tool_step("open", "Open an issue", open_setup)],
        ),
    ];
    let route = BranchStep {
        id: "route".to_string(),
        name: "Route by topic".to_string(),
        outputs,
    };
    Step::Branch(route)
}

/// `WORKFLOW`.
pub fn workflow() -> Workflow {
    let trigger = TriggerStep {
        id: "trigger".to_string(),
        name: "New email".to_string(),
        tool: tool_setup(ToolId::Gmail, "new-email", &[("mailbox", SUPPORT_MAILBOX)]),
    };
    let send_pairs = [("from", SUPPORT_MAILBOX), ("body", "{{reply}}")];
    let send = OutputStep {
        id: "send".to_string(),
        name: "Send the reply".to_string(),
        tool: tool_setup(ToolId::Gmail, "send-reply", &send_pairs),
    };
    let steps = vec![
        Step::Trigger(trigger),
        agent_step(
            "classify",
            "Read and classify",
            SeriesSlot::One,
            classify_setup(),
        ),
        route_step(),
        agent_step("write", "Write the reply", SeriesSlot::Two, write_setup()),
        Step::Output(send),
    ];
    Workflow {
        name: "Order question triage".to_string(),
        steps,
    }
}

pub struct DemoStep {
    pub id: &'static str,
    pub name: &'static str,
    pub after_id: &'static str,
    pub entry_id: &'static str,
    pub instructions: &'static str,
}

/// What the demonstration adds to the Delivery branch, under the step it selects first.
pub const DEMO_STEP: DemoStep = DemoStep {
    id: "draft",
    name: "Draft the update",
    after_id: "track",
    entry_id: "model-claude-haiku",
    instructions: "Say where the parcel is and when it should arrive. Two sentences, no jargon.",
};

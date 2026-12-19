use crate::components::lib::brand_logos::BrandSlug;

pub const INSTRUCTIONS_LIMIT: usize = 600;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelId {
    ClaudeHaiku,
    ClaudeSonnet,
    GptMini,
    GeminiPro,
}

impl ModelId {
    /// The value the model picker gives this model.
    pub fn value(self) -> &'static str {
        match self {
            ModelId::ClaudeHaiku => "claude-haiku",
            ModelId::ClaudeSonnet => "claude-sonnet",
            ModelId::GptMini => "gpt-mini",
            ModelId::GeminiPro => "gemini-pro",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Model {
    pub id: ModelId,
    pub name: &'static str,
    pub brand: BrandSlug,
    /// A coarse word for the demo, not a fact about the model.
    pub hint: &'static str,
}

/// Families without a version number.
pub static MODELS: [Model; 4] = [
    Model {
        id: ModelId::ClaudeHaiku,
        name: "Claude Haiku",
        brand: BrandSlug::Claude,
        hint: "Quick replies",
    },
    Model {
        id: ModelId::ClaudeSonnet,
        name: "Claude Sonnet",
        brand: BrandSlug::Claude,
        hint: "Everyday work",
    },
    Model {
        id: ModelId::GptMini,
        name: "GPT mini",
        brand: BrandSlug::OpenAi,
        hint: "Bulk tasks",
    },
    Model {
        id: ModelId::GeminiPro,
        name: "Gemini Pro",
        brand: BrandSlug::Gemini,
        hint: "Long documents",
    },
];

pub fn model_of(id: ModelId) -> Model {
    let found = MODELS.iter().find(|candidate| candidate.id == id);
    let model = found.unwrap_or(&MODELS[0]);
    *model
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolId {
    Orders,
    Email,
    Refunds,
    Drive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AgentTool {
    pub id: ToolId,
    pub name: &'static str,
    /// What switching it on lets the agent do.
    pub allows: &'static str,
    pub brand: Option<BrandSlug>,
}

pub static TOOLS: [AgentTool; 4] = [
    AgentTool {
        id: ToolId::Orders,
        name: "Look up orders",
        allows: "Reads an order, its items and where the parcel is",
        brand: None,
    },
    AgentTool {
        id: ToolId::Email,
        name: "Send email",
        allows: "Sends as support@solwaybooks.example, after you approve",
        brand: Some(BrandSlug::Gmail),
    },
    AgentTool {
        id: ToolId::Refunds,
        name: "Refund a payment",
        allows: "Refunds up to $50 on its own and asks you above that",
        brand: Some(BrandSlug::Stripe),
    },
    AgentTool {
        id: ToolId::Drive,
        name: "Read shared files",
        allows: "Reads the Support folder, never writes to it",
        brand: Some(BrandSlug::GoogleDrive),
    },
];

/// Which tools the agent may use, one switch per tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToolSwitches {
    orders: bool,
    email: bool,
    refunds: bool,
    drive: bool,
}

impl ToolSwitches {
    pub fn is_on(self, id: ToolId) -> bool {
        match id {
            ToolId::Orders => self.orders,
            ToolId::Email => self.email,
            ToolId::Refunds => self.refunds,
            ToolId::Drive => self.drive,
        }
    }

    /// The same switches, with the one of `id` set to `is_on`.
    pub fn with(self, id: ToolId, is_on: bool) -> Self {
        let mut next = self;
        match id {
            ToolId::Orders => next.orders = is_on,
            ToolId::Email => next.email = is_on,
            ToolId::Refunds => next.refunds = is_on,
            ToolId::Drive => next.drive = is_on,
        }
        next
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KnowledgeFile {
    pub id: &'static str,
    pub name: &'static str,
    pub size: &'static str,
}

pub static FIRST_FILES: [KnowledgeFile; 2] = [
    KnowledgeFile {
        id: "returns",
        name: "Returns policy.pdf",
        size: "184 KB",
    },
    KnowledgeFile {
        id: "shipping",
        name: "Shipping times.md",
        size: "12 KB",
    },
];

/// The sample files Add a file brings in, in order. Nothing leaves the
/// page.
pub static SAMPLE_FILES: [KnowledgeFile; 2] = [
    KnowledgeFile {
        id: "gift-cards",
        name: "Gift cards FAQ.pdf",
        size: "96 KB",
    },
    KnowledgeFile {
        id: "price-list",
        name: "Price list autumn.csv",
        size: "41 KB",
    },
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentConfig {
    pub name: String,
    pub model_id: ModelId,
    pub instructions: String,
    pub tools: ToolSwitches,
    pub file_ids: Vec<&'static str>,
}

pub const LIVE_VERSION: u32 = 3;

pub const LIVE_INSTRUCTIONS: &str = "You answer customers of Solway Books. Be brief and kind. Look the order up before you answer a question about it.";

/// What version 3 runs with today.
pub fn live_config() -> AgentConfig {
    let tools = ToolSwitches {
        orders: true,
        email: true,
        refunds: false,
        drive: false,
    };
    let file_ids = FIRST_FILES.iter().map(|file| file.id).collect();
    AgentConfig {
        name: String::from("Refunds helper"),
        model_id: ModelId::ClaudeHaiku,
        instructions: String::from(LIVE_INSTRUCTIONS),
        tools,
        file_ids,
    }
}

/// The live instructions with the sentence the demonstration adds.
pub const DEMO_INSTRUCTIONS: &str = "You answer customers of Solway Books. Be brief and kind. Look the order up before you answer a question about it. Refund a damaged item at once when the order is under $50.";

pub const DEMO_QUESTION: &str = "My copy of The Salt Road arrived torn. Can I get my money back?";

pub const REPLY_WITH_REFUND: &str = "I am sorry about the torn copy. I found order SB-20418 and refunded the $18.90. It reaches your card in 5 to 7 business days.";

pub const REPLY_WITHOUT_REFUND: &str = "I am sorry about the torn copy. I found order SB-20418, but I cannot refund it myself. I have passed it to the team.";

pub const REPLY_WITHOUT_ORDERS: &str = "I am sorry about the torn copy. Could you send me the order number, so the team can look it up?";

pub const SAMPLE_COUNT: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sample {
    pub prompt: &'static str,
    /// The tool the agent needs to pass this sample.
    pub needs: Option<ToolId>,
    pub failure: &'static str,
}

pub static SAMPLES: [Sample; SAMPLE_COUNT] = [
    Sample {
        prompt: "Where is my order?",
        needs: Some(ToolId::Orders),
        failure: "The agent cannot look the order up",
    },
    Sample {
        prompt: "My book arrived torn, I want a refund",
        needs: Some(ToolId::Refunds),
        failure: "The agent has no way to refund",
    },
    Sample {
        prompt: "This is the worst shop I have ever used",
        needs: None,
        failure: "The reply was not calm",
    },
];

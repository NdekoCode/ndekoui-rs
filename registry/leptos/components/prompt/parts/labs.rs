//! The labs and the models the prompt demos choose from.
#![allow(dead_code, reason = "each item uses only some of the helpers")]

use crate::components::lib::brand_logos::BrandSlug;

/// The labs whose models answer in the demos.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LabId {
    Anthropic,
    OpenAi,
    Google,
    DeepSeek,
}

impl LabId {
    /// The lab's id as React writes it, as in element ids.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Anthropic => "anthropic",
            Self::OpenAi => "openai",
            Self::Google => "google",
            Self::DeepSeek => "deepseek",
        }
    }
}

/// A lab: its name and the brand its tile shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lab {
    pub id: LabId,
    pub name: &'static str,
    pub brand: BrandSlug,
}

/// What a model can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Capability {
    Vision,
    Tools,
    Reasoning,
    LongContext,
}

/// A coarse tier: `One` is the slowest or the cheapest, `Three` the fastest
/// or the dearest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    One,
    Two,
    Three,
}

/// A model of the picker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelOption {
    pub id: &'static str,
    pub name: &'static str,
    pub lab: LabId,
    /// How many tokens the model reads at once. Illustrative in the demos.
    pub context_tokens: u32,
    pub speed: Tier,
    pub price: Tier,
    pub capabilities: &'static [Capability],
    pub hint: &'static str,
}

pub const LABS: [Lab; 4] = [
    Lab {
        id: LabId::Anthropic,
        name: "Anthropic",
        brand: BrandSlug::Claude,
    },
    Lab {
        id: LabId::OpenAi,
        name: "OpenAI",
        brand: BrandSlug::OpenAi,
    },
    Lab {
        id: LabId::Google,
        name: "Google",
        brand: BrandSlug::Gemini,
    },
    Lab {
        id: LabId::DeepSeek,
        name: "DeepSeek",
        brand: BrandSlug::DeepSeek,
    },
];

/// Families without a version number; context, speed and price are coarse
/// tiers for the demos, not facts about a model.
pub const MODELS: [ModelOption; 6] = [
    ModelOption {
        id: "claude-haiku",
        name: "Claude Haiku",
        lab: LabId::Anthropic,
        context_tokens: 200_000,
        speed: Tier::Three,
        price: Tier::One,
        capabilities: &[Capability::Tools],
        hint: "Quick replies and small edits",
    },
    ModelOption {
        id: "claude-sonnet",
        name: "Claude Sonnet",
        lab: LabId::Anthropic,
        context_tokens: 200_000,
        speed: Tier::Two,
        price: Tier::Two,
        capabilities: &[
            Capability::Vision,
            Capability::Tools,
            Capability::LongContext,
        ],
        hint: "Everyday work across long files",
    },
    ModelOption {
        id: "claude-opus",
        name: "Claude Opus",
        lab: LabId::Anthropic,
        context_tokens: 200_000,
        speed: Tier::One,
        price: Tier::Three,
        capabilities: &[
            Capability::Vision,
            Capability::Tools,
            Capability::Reasoning,
            Capability::LongContext,
        ],
        hint: "Hard problems that need a plan",
    },
    ModelOption {
        id: "gpt-mini",
        name: "GPT mini",
        lab: LabId::OpenAi,
        context_tokens: 128_000,
        speed: Tier::Three,
        price: Tier::One,
        capabilities: &[Capability::Tools],
        hint: "Cheap bulk tasks",
    },
    ModelOption {
        id: "gemini-pro",
        name: "Gemini Pro",
        lab: LabId::Google,
        context_tokens: 1_000_000,
        speed: Tier::One,
        price: Tier::Three,
        capabilities: &[
            Capability::Vision,
            Capability::Tools,
            Capability::Reasoning,
            Capability::LongContext,
        ],
        hint: "Whole repositories at once",
    },
    ModelOption {
        id: "deepseek",
        name: "DeepSeek",
        lab: LabId::DeepSeek,
        context_tokens: 64_000,
        speed: Tier::Two,
        price: Tier::One,
        capabilities: &[Capability::Tools, Capability::Reasoning],
        hint: "Reasoning on a budget",
    },
];

pub const CAPABILITIES: [Capability; 4] = [
    Capability::Vision,
    Capability::Tools,
    Capability::Reasoning,
    Capability::LongContext,
];

/// `CAPABILITY_LABEL`.
pub const fn capability_label_of(capability: Capability) -> &'static str {
    match capability {
        Capability::Vision => "Vision",
        Capability::Tools => "Tools",
        Capability::Reasoning => "Reasoning",
        Capability::LongContext => "Long context",
    }
}

/// `SPEED_WORD`.
pub const fn speed_word_of(speed: Tier) -> &'static str {
    match speed {
        Tier::One => "Slow",
        Tier::Two => "Medium speed",
        Tier::Three => "Fast",
    }
}

/// `PRICE_WORD`.
pub const fn price_word_of(price: Tier) -> &'static str {
    match price {
        Tier::One => "Low price",
        Tier::Two => "Medium price",
        Tier::Three => "High price",
    }
}

const FALLBACK_LAB: Lab = LABS[0];

const FALLBACK_MODEL: ModelOption = MODELS[0];

/// The lab `id` names.
pub fn lab_of(id: LabId) -> Lab {
    let found = LABS.into_iter().find(|candidate| candidate.id == id);
    found.unwrap_or(FALLBACK_LAB)
}

/// The model `id` names, or the first model.
pub fn model_of(id: &str) -> ModelOption {
    let found = MODELS.into_iter().find(|candidate| candidate.id == id);
    found.unwrap_or(FALLBACK_MODEL)
}

/// 32k, 200k, 1M.
pub fn context_label_of(tokens: u32) -> String {
    let count = f64::from(tokens);
    let is_million = tokens >= 1_000_000;
    if is_million {
        let millions = (count / 1_000_000.0).round();
        return format!("{millions}M");
    }
    let thousands = (count / 1000.0).round();
    format!("{thousands}k")
}

#![allow(dead_code, reason = "each scene uses only some of the models")]

use crate::components::lib::brand_logos::BrandSlug;

/// A model a scene shows: its mark and the name people call it by,
/// without a version number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneModel {
    pub id: &'static str,
    pub name: &'static str,
    pub brand: BrandSlug,
}

pub const CLAUDE: SceneModel = SceneModel {
    id: "claude",
    name: "Claude",
    brand: BrandSlug::Claude,
};

pub const CHATGPT: SceneModel = SceneModel {
    id: "chatgpt",
    name: "ChatGPT",
    brand: BrandSlug::OpenAi,
};

pub const GEMINI: SceneModel = SceneModel {
    id: "gemini",
    name: "Gemini",
    brand: BrandSlug::Gemini,
};

pub const MISTRAL: SceneModel = SceneModel {
    id: "mistral",
    name: "Mistral",
    brand: BrandSlug::Mistral,
};

pub const DEEPSEEK: SceneModel = SceneModel {
    id: "deepseek",
    name: "DeepSeek",
    brand: BrandSlug::DeepSeek,
};

pub const LLAMA: SceneModel = SceneModel {
    id: "llama",
    name: "Llama",
    brand: BrandSlug::Meta,
};

pub const GROK: SceneModel = SceneModel {
    id: "grok",
    name: "Grok",
    brand: BrandSlug::Grok,
};

pub const QWEN: SceneModel = SceneModel {
    id: "qwen",
    name: "Qwen",
    brand: BrandSlug::Qwen,
};

pub const COMMAND: SceneModel = SceneModel {
    id: "command",
    name: "Command",
    brand: BrandSlug::Cohere,
};

pub const SONAR: SceneModel = SceneModel {
    id: "sonar",
    name: "Sonar",
    brand: BrandSlug::Perplexity,
};

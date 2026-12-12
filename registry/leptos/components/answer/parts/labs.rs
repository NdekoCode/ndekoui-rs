use crate::components::lib::brand_logos::BrandSlug;

/// The labs whose models answer in the demos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabId {
    Anthropic,
    OpenAi,
    Google,
}

/// A lab: its name and the brand its tile shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lab {
    pub id: LabId,
    pub name: &'static str,
    pub brand: BrandSlug,
}

pub const LABS: [Lab; 3] = [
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
];

const FALLBACK_LAB: Lab = LABS[0];

/// The lab `id` names.
pub fn lab_of(id: LabId) -> Lab {
    let found = LABS.into_iter().find(|candidate| candidate.id == id);
    found.unwrap_or(FALLBACK_LAB)
}

use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::words::words_of;

pub const BRAND_NAME: &str = "Quenby";

pub const ASSISTANT_NAME: &str = "Quenby";

pub const ASSISTANT_SERIES: SeriesSlot = SeriesSlot::One;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelId {
    ClaudeSonnet,
    ClaudeOpus,
    GptMini,
    GeminiPro,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModelOption {
    pub id: ModelId,
    /// The value of the model in its menu.
    pub key: &'static str,
    pub name: &'static str,
    pub brand: BrandSlug,
    pub usd_per_thousand_tokens: f64,
}

/// Coarse price tiers, not the price list of any maker. The figures are
/// illustrative.
pub const MODELS: [ModelOption; 4] = [
    ModelOption {
        id: ModelId::ClaudeSonnet,
        key: "claude-sonnet",
        name: "Claude Sonnet",
        brand: BrandSlug::Claude,
        usd_per_thousand_tokens: 0.006,
    },
    ModelOption {
        id: ModelId::ClaudeOpus,
        key: "claude-opus",
        name: "Claude Opus",
        brand: BrandSlug::Claude,
        usd_per_thousand_tokens: 0.03,
    },
    ModelOption {
        id: ModelId::GptMini,
        key: "gpt-mini",
        name: "GPT mini",
        brand: BrandSlug::OpenAi,
        usd_per_thousand_tokens: 0.002,
    },
    ModelOption {
        id: ModelId::GeminiPro,
        key: "gemini-pro",
        name: "Gemini Pro",
        brand: BrandSlug::Gemini,
        usd_per_thousand_tokens: 0.008,
    },
];

pub const STARTING_MODEL: ModelId = ModelId::ClaudeSonnet;

pub const DEMO_MODEL: ModelId = ModelId::ClaudeOpus;

pub fn model_of(id: ModelId) -> ModelOption {
    let found = MODELS.iter().find(|candidate| candidate.id == id);
    found.copied().unwrap_or(MODELS[0])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Day {
    Today,
    Yesterday,
    PreviousWeek,
}

impl Day {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Today => "Today",
            Self::Yesterday => "Yesterday",
            Self::PreviousWeek => "Previous 7 days",
        }
    }
}

pub const DAYS: [Day; 3] = [Day::Today, Day::Yesterday, Day::PreviousWeek];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    Person,
    Assistant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChatLine {
    pub from: Speaker,
    pub text: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chat {
    pub id: &'static str,
    pub day: Day,
    pub title: &'static str,
    pub lines: &'static [ChatLine],
}

pub const LIVE_ID: &str = "live";

pub const NEW_ID: &str = "new";

pub const NEW_CHAT_TITLE: &str = "New chat";

pub const LIVE_TITLE: &str = "Goma lot to Antwerp";

const fn person(text: &'static str) -> ChatLine {
    ChatLine {
        from: Speaker::Person,
        text,
    }
}

const fn assistant(text: &'static str) -> ChatLine {
    ChatLine {
        from: Speaker::Assistant,
        text,
    }
}

/// Invented chats about an invented exporter. They only open as read-only
/// transcripts.
pub const CHATS: [Chat; 7] = [
    Chat {
        id: "stock",
        day: Day::Today,
        title: "Weekly stock count",
        lines: &[
            person("Which depots have not sent their stock count this week?"),
            assistant(
                "Kinshasa and Goma have. Lubumbashi is the only depot still missing, and its count is due today.",
            ),
        ],
    },
    Chat {
        id: "numbering",
        day: Day::Today,
        title: "Invoice numbering rules",
        lines: &[
            person("What numbering do we use for credit notes?"),
            assistant(
                "Credit notes carry the prefix CN and the year, then a four digit counter, for example CN-2026-0042.",
            ),
        ],
    },
    Chat {
        id: "insurance",
        day: Day::Yesterday,
        title: "Carrier insurance clauses",
        lines: &[
            person("Summarise the insurance clause in the carrier contract."),
            assistant(
                "Cargo is covered up to 80,000 USD per shipment. Anything above needs a rider, which the carrier prices on request.",
            ),
        ],
    },
    Chat {
        id: "hiring",
        day: Day::Yesterday,
        title: "Lubumbashi depot hiring plan",
        lines: &[
            person("Draft a hiring plan for two loaders at the Lubumbashi depot."),
            assistant(
                "Post the role on 12 November, interview the week of 17 November and confirm both offers by 25 November, so they start on 1 December.",
            ),
        ],
    },
    Chat {
        id: "customs",
        day: Day::PreviousWeek,
        title: "Customs checklist for coffee",
        lines: &[
            person("List the documents for a coffee export from Goma."),
            assistant(
                "The certificate of origin, the phytosanitary certificate, the packing list, the commercial invoice and the export declaration, all filed before loading.",
            ),
        ],
    },
    Chat {
        id: "brief",
        day: Day::PreviousWeek,
        title: "Supplier brief in French",
        lines: &[
            person("Translate the supplier brief into French."),
            assistant(
                "Done. I kept the product names in English and used the formal vous throughout.",
            ),
        ],
    },
    Chat {
        id: "fuel",
        day: Day::PreviousWeek,
        title: "Kinshasa fuel price sheet",
        lines: &[
            person("Update the fuel price sheet for Kinshasa."),
            assistant(
                "The sheet lists the three stations you track. Prices stay marked as estimates until you confirm them.",
            ),
        ],
    },
];

pub fn chat_of(id: &str) -> &'static Chat {
    let found = CHATS.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&CHATS[0])
}

pub const QUESTION: &str =
    "Can the Goma coffee lot reach Antwerp before 28 November, and what will it cost?";

/// The live chat suggests the question its run answers. A new chat
/// suggests others, which only get the stock reply.
pub const LIVE_SUGGESTIONS: &[&str] = &[QUESTION];

pub const NEW_SUGGESTIONS: &[&str] = &[
    "Summarise the carrier contract for the Lubumbashi depot",
    "Draft a reminder for the unpaid invoices from Kinshasa",
    "List what a new depot in Goma needs before it opens",
];

pub const THOUGHT: &str = "The question has two parts, a date and a cost. I need the booking notes, the sailing dates and the forwarder rates for the route that fits the date. The rate sheet belongs to the forwarder, so I will ask before I open it.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepId {
    Booking,
    Sailings,
    Rates,
    Customs,
    Answer,
}

impl StepId {
    /// The step's key in a list.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Booking => "booking",
            Self::Sailings => "sailings",
            Self::Rates => "rates",
            Self::Customs => "customs",
            Self::Answer => "answer",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallId {
    Notes,
    Sailings,
    Rates,
    Customs,
}

impl CallId {
    /// The call's key in a list.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Notes => "notes",
            Self::Sailings => "sailings",
            Self::Rates => "rates",
            Self::Customs => "customs",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlanSeed {
    pub id: StepId,
    pub title: &'static str,
    pub call_id: Option<CallId>,
}

pub const PLAN: [PlanSeed; 5] = [
    PlanSeed {
        id: StepId::Booking,
        title: "Read the booking notes",
        call_id: Some(CallId::Notes),
    },
    PlanSeed {
        id: StepId::Sailings,
        title: "Check the sailing dates",
        call_id: Some(CallId::Sailings),
    },
    PlanSeed {
        id: StepId::Rates,
        title: "Read the forwarder rates",
        call_id: Some(CallId::Rates),
    },
    PlanSeed {
        id: StepId::Customs,
        title: "Check the customs deadline",
        call_id: Some(CallId::Customs),
    },
    PlanSeed {
        id: StepId::Answer,
        title: "Write the answer",
        call_id: None,
    },
];

pub fn plan_seed_of(id: StepId) -> &'static PlanSeed {
    let found = PLAN.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&PLAN[0])
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CallSeed {
    pub id: CallId,
    pub title: &'static str,
    pub brand: BrandSlug,
    pub product: &'static str,
    pub input_tokens: u32,
    pub output_tokens: u32,
}

pub const CALLS: [CallSeed; 4] = [
    CallSeed {
        id: CallId::Notes,
        title: "Goma lot 14, booking notes",
        brand: BrandSlug::Notion,
        product: "Notion",
        input_tokens: 1420,
        output_tokens: 180,
    },
    CallSeed {
        id: CallId::Sailings,
        title: "Sailing calendar, November",
        brand: BrandSlug::GoogleCalendar,
        product: "Google Calendar",
        input_tokens: 960,
        output_tokens: 120,
    },
    CallSeed {
        id: CallId::Rates,
        title: "Forwarder rate sheet, November",
        brand: BrandSlug::GoogleDrive,
        product: "Google Drive",
        input_tokens: 2310,
        output_tokens: 260,
    },
    CallSeed {
        id: CallId::Customs,
        title: "SHIP-31 Certificate of origin",
        brand: BrandSlug::Linear,
        product: "Linear",
        input_tokens: 840,
        output_tokens: 110,
    },
];

pub fn call_seed_of(id: CallId) -> &'static CallSeed {
    let found = CALLS.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&CALLS[0])
}

/// The tokens a run or a part of it used.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tokens {
    pub input: u32,
    pub output: u32,
}

pub const THOUGHT_USAGE: Tokens = Tokens {
    input: 640,
    output: 210,
};

pub const ANSWER_USAGE: Tokens = Tokens {
    input: 0,
    output: 310,
};

pub const CONTEXT_LIMIT: u32 = 200_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Source {
    pub number: usize,
    pub title: &'static str,
    pub excerpt: &'static str,
    pub brand: BrandSlug,
    pub product: &'static str,
}

pub const SOURCES: [Source; 4] = [
    Source {
        number: 1,
        title: "Goma lot 14, booking notes",
        excerpt: "14 pallets, ready to load on 12 November",
        brand: BrandSlug::Notion,
        product: "Notion",
    },
    Source {
        number: 2,
        title: "Sailing calendar, November",
        excerpt: "Mombasa to Antwerp, leaves 15 November",
        brand: BrandSlug::GoogleCalendar,
        product: "Google Calendar",
    },
    Source {
        number: 3,
        title: "Forwarder rate sheet, November",
        excerpt: "Mombasa 2,140 USD, Dar es Salaam 2,450 USD",
        brand: BrandSlug::GoogleDrive,
        product: "Google Drive",
    },
    Source {
        number: 4,
        title: "SHIP-31 Certificate of origin",
        excerpt: "To be filed by 20 November, still open",
        brand: BrandSlug::Linear,
        product: "Linear",
    },
];

pub fn source_of(number: usize) -> &'static Source {
    let found = SOURCES.iter().find(|candidate| candidate.number == number);
    found.unwrap_or(&SOURCES[0])
}

const ANSWER: &str = "Yes, through Mombasa. The lot is 14 pallets and ready to load on 12 November. [1] The only sailing that lands in Antwerp before 28 November leaves Mombasa on 15 November. [2] The forwarder quotes 2,140 USD for the lot on that route, 310 USD less than through Dar es Salaam. [3] The certificate of origin has to be filed by 20 November, and its issue is still open. [4]";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnswerToken {
    Word(String),
    Cite(usize),
}

/// The number of a mark such as `[2]`, none for a word.
fn cited_number_of(piece: &str) -> Option<usize> {
    let opened = piece.strip_prefix('[')?;
    let digits = opened.strip_suffix(']')?;
    let has_digits = !digits.is_empty();
    let is_all_digits = digits.chars().all(|character| character.is_ascii_digit());
    let is_number = has_digits && is_all_digits;
    if !is_number {
        return None;
    }
    digits.parse().ok()
}

fn token_of(piece: String) -> AnswerToken {
    let cited = cited_number_of(&piece);
    let Some(source) = cited else {
        return AnswerToken::Word(piece);
    };
    AnswerToken::Cite(source)
}

pub fn answer_tokens() -> Vec<AnswerToken> {
    let pieces = words_of(ANSWER);
    pieces.into_iter().map(token_of).collect()
}

pub const FORWARDER_NAME: &str = "Jean-Pierre Kasongo";

pub const FORWARDER_ROLE: &str = "Forwarder, Mombasa desk";

pub const REQUEST_FILE: &str = "Forwarder rate sheet, November";

pub const REQUEST_ACCESS: &str = "Read only, for this run";

pub const REQUEST_REASON: &str = "The Mombasa and Dar es Salaam quotes are only in this sheet";

pub const DECLINED_LINE: &str =
    "Not read. The run stopped before the rates, so there is no cost to give yet";

pub const STOPPED_LINE: &str = "Stopped by you. The steps that were left did not run";

pub const FOLLOW_UP_REPLY: &str =
    "This demonstration plays one scripted run. Replay it to watch it again.";

use std::sync::LazyLock;

use crate::components::lib::brand_logos::BrandSlug;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DimensionId {
    Agent,
    Model,
    Day,
    Status,
    Tool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MeasureId {
    Runs,
    Cost,
    Tokens,
    Duration,
}

/// A field of the runs: a dimension to group or filter by, or a measure
/// the cells add up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FieldId {
    Dimension(DimensionId),
    Measure(MeasureId),
}

impl FieldId {
    /// The field's name in ids, keys and the demonstration's presses.
    pub fn key(self) -> &'static str {
        match self {
            Self::Dimension(DimensionId::Agent) => "agent",
            Self::Dimension(DimensionId::Model) => "model",
            Self::Dimension(DimensionId::Day) => "day",
            Self::Dimension(DimensionId::Status) => "status",
            Self::Dimension(DimensionId::Tool) => "tool",
            Self::Measure(MeasureId::Runs) => "runs",
            Self::Measure(MeasureId::Cost) => "cost",
            Self::Measure(MeasureId::Tokens) => "tokens",
            Self::Measure(MeasureId::Duration) => "duration",
        }
    }

    pub fn is_measure(self) -> bool {
        matches!(self, Self::Measure(_))
    }
}

pub struct Field {
    pub id: FieldId,
    pub label: &'static str,
}

pub const DIMENSIONS: [DimensionId; 5] = [
    DimensionId::Agent,
    DimensionId::Model,
    DimensionId::Day,
    DimensionId::Status,
    DimensionId::Tool,
];

pub const MEASURES: [MeasureId; 4] = [
    MeasureId::Runs,
    MeasureId::Cost,
    MeasureId::Tokens,
    MeasureId::Duration,
];

pub static FIELDS: [Field; 9] = [
    Field {
        id: FieldId::Dimension(DimensionId::Agent),
        label: "Agent",
    },
    Field {
        id: FieldId::Dimension(DimensionId::Model),
        label: "Model",
    },
    Field {
        id: FieldId::Dimension(DimensionId::Day),
        label: "Day",
    },
    Field {
        id: FieldId::Dimension(DimensionId::Status),
        label: "Status",
    },
    Field {
        id: FieldId::Dimension(DimensionId::Tool),
        label: "Tool",
    },
    Field {
        id: FieldId::Measure(MeasureId::Runs),
        label: "Runs",
    },
    Field {
        id: FieldId::Measure(MeasureId::Cost),
        label: "Cost",
    },
    Field {
        id: FieldId::Measure(MeasureId::Tokens),
        label: "Tokens",
    },
    Field {
        id: FieldId::Measure(MeasureId::Duration),
        label: "Duration",
    },
];

pub fn field_of(id: FieldId) -> &'static Field {
    let field = FIELDS.iter().find(|candidate| candidate.id == id);
    field.unwrap_or(&FIELDS[0])
}

/// The values of each dimension, in the order the table lists them.
pub fn dimension_values_of(dimension: DimensionId) -> &'static [&'static str] {
    match dimension {
        DimensionId::Agent => &["Planner", "Researcher", "Writer", "Reviewer", "Coder"],
        DimensionId::Model => &["Claude Sonnet", "Claude Haiku", "GPT mini", "Gemini Pro"],
        DimensionId::Day => &["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
        DimensionId::Status => &["Done", "Failed"],
        DimensionId::Tool => &["GitHub", "Linear", "Notion", "Web search"],
    }
}

/// The marks of the model makers and of the tools, shown beside their name.
pub fn value_brand_of(value: &str) -> Option<BrandSlug> {
    match value {
        "Claude Sonnet" => Some(BrandSlug::Claude),
        "Claude Haiku" => Some(BrandSlug::Claude),
        "GPT mini" => Some(BrandSlug::OpenAi),
        "Gemini Pro" => Some(BrandSlug::Gemini),
        "GitHub" => Some(BrandSlug::GitHub),
        "Linear" => Some(BrandSlug::Linear),
        "Notion" => Some(BrandSlug::Notion),
        _ => None,
    }
}

/// One run of last week.
pub struct RunRecord {
    agent: &'static str,
    model: &'static str,
    day: &'static str,
    status: &'static str,
    tool: &'static str,
    runs: f64,
    cost: f64,
    tokens: f64,
    duration: f64,
}

impl RunRecord {
    pub fn value_of(&self, dimension: DimensionId) -> &'static str {
        match dimension {
            DimensionId::Agent => self.agent,
            DimensionId::Model => self.model,
            DimensionId::Day => self.day,
            DimensionId::Status => self.status,
            DimensionId::Tool => self.tool,
        }
    }

    pub fn figure_of(&self, measure: MeasureId) -> f64 {
        match measure {
            MeasureId::Runs => self.runs,
            MeasureId::Cost => self.cost,
            MeasureId::Tokens => self.tokens,
            MeasureId::Duration => self.duration,
        }
    }
}

struct AgentProfile {
    agent: &'static str,
    models: &'static [&'static str],
    tools: &'static [&'static str],
    /// Runs on a working day.
    runs_per_day: f64,
    cost_usd: f64,
    tokens: f64,
    duration_ms: f64,
}

const PROFILES: [AgentProfile; 5] = [
    AgentProfile {
        agent: "Planner",
        models: &["Gemini Pro"],
        tools: &["Linear", "Notion"],
        runs_per_day: 2.0,
        cost_usd: 0.62,
        tokens: 48_000.0,
        duration_ms: 94_000.0,
    },
    AgentProfile {
        agent: "Researcher",
        models: &["Claude Sonnet", "Claude Haiku"],
        tools: &["Web search", "Notion"],
        runs_per_day: 4.0,
        cost_usd: 0.31,
        tokens: 36_000.0,
        duration_ms: 141_000.0,
    },
    AgentProfile {
        agent: "Writer",
        models: &["GPT mini"],
        tools: &["Notion"],
        runs_per_day: 3.0,
        cost_usd: 0.12,
        tokens: 22_000.0,
        duration_ms: 52_000.0,
    },
    AgentProfile {
        agent: "Reviewer",
        models: &["Claude Sonnet"],
        tools: &["GitHub", "Linear"],
        runs_per_day: 3.0,
        cost_usd: 0.27,
        tokens: 31_000.0,
        duration_ms: 77_000.0,
    },
    AgentProfile {
        agent: "Coder",
        models: &["Claude Sonnet", "Claude Haiku"],
        tools: &["GitHub"],
        runs_per_day: 5.0,
        cost_usd: 0.84,
        tokens: 91_000.0,
        duration_ms: 228_000.0,
    },
];

/// Fewer runs at the weekend.
const DAY_LOAD: [f64; 7] = [1.0, 1.0, 1.0, 1.0, 1.0, 0.4, 0.3];

/// One run in this many fails.
const FAILURE_EVERY: usize = 9;

/// A fixed seed, so the page reads the same on the server and in the
/// browser.
const SEED: u32 = 20_261_112;

const MODULUS: f64 = 4_294_967_296.0;

const MULTIPLIER: u32 = 1_664_525;

const INCREMENT: u32 = 1_013_904_223;

/// Numbers between 0 and 1 drawn from the seed, as React's `createRandom`:
/// its sum modulo 2^32 is the wrapping sum of a `u32`.
struct Random {
    state: u32,
}

impl Random {
    fn next(&mut self) -> f64 {
        let scaled = self.state.wrapping_mul(MULTIPLIER);
        self.state = scaled.wrapping_add(INCREMENT);
        f64::from(self.state) / MODULUS
    }
}

fn pick(values: &[&'static str], roll: f64) -> &'static str {
    let scaled = roll * values.len() as f64;
    let index = scaled.floor() as usize;
    let picked = values.get(index);
    picked.copied().unwrap_or_default()
}

/// Between 0.6 and 1.4 times the usual figure.
fn swing_of(roll: f64) -> f64 {
    0.6 + roll * 0.8
}

fn status_of(run_number: usize) -> &'static str {
    if run_number.is_multiple_of(FAILURE_EVERY) {
        return "Failed";
    }
    "Done"
}

/// `Number(value.toFixed(3))`: the figure kept to three decimals.
pub fn thousandths_of(value: f64) -> f64 {
    let fixed = format!("{value:.3}");
    let parsed = fixed.parse();
    parsed.unwrap_or(value)
}

fn records_of() -> Vec<RunRecord> {
    let mut random = Random { state: SEED };
    let mut records = Vec::new();
    let days = dimension_values_of(DimensionId::Day);
    let numbered_days = days.iter().copied().enumerate();
    for (day_index, day) in numbered_days {
        for profile in &PROFILES {
            let load = profile.runs_per_day * DAY_LOAD[day_index];
            let rounded = load.round();
            let run_count = rounded.max(1.0) as usize;
            for _ in 0..run_count {
                let swing_roll = random.next();
                let swing = swing_of(swing_roll);
                let run_number = records.len() + 1;
                let model_roll = random.next();
                let model = pick(profile.models, model_roll);
                let tool_roll = random.next();
                let tool = pick(profile.tools, tool_roll);
                let status = status_of(run_number);
                let swung_cost = profile.cost_usd * swing;
                let cost = thousandths_of(swung_cost);
                let tokens = profile.tokens * swing;
                let duration = profile.duration_ms * swing;
                records.push(RunRecord {
                    agent: profile.agent,
                    model,
                    day,
                    status,
                    tool,
                    runs: 1.0,
                    cost,
                    tokens: tokens.round(),
                    duration: duration.round(),
                });
            }
        }
    }
    records
}

/// One record per run of last week. Invented and illustrative.
pub static RECORDS: LazyLock<Vec<RunRecord>> = LazyLock::new(records_of);

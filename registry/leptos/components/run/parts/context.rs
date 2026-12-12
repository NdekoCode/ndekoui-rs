//! What fills a model's context window: its parts, the room left and what
//! is held back for the answer, for a conversation that grows turn by turn
//! and folds its older turns into a summary.

use crate::components::lib::hatch::hatch_of;

/// A part of the context.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContextPartId {
    System,
    Tools,
    Files,
    Summary,
    Conversation,
}

impl ContextPartId {
    /// The part's name in keys and attributes.
    pub const fn key(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Tools => "tools",
            Self::Files => "files",
            Self::Summary => "summary",
            Self::Conversation => "conversation",
        }
    }

    /// Parts are parts of one whole, not entities: they take the chart ramp
    /// and a muted fill, never the series.
    pub const fn fill(self) -> &'static str {
        match self {
            Self::System => "color-mix(in oklab, var(--muted-foreground) 30%, transparent)",
            Self::Tools => "var(--chart-3)",
            Self::Files => "var(--chart-2)",
            Self::Summary => "var(--chart-4)",
            Self::Conversation => "var(--chart-1)",
        }
    }
}

/// A place in the window: one of its parts, the room left, or what is held
/// back for the answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContextSlot {
    Part(ContextPartId),
    Free,
    Reserve,
}

impl ContextSlot {
    /// The slot's name in keys and attributes.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Part(id) => id.key(),
            Self::Free => "free",
            Self::Reserve => "reserve",
        }
    }
}

/// A file, a tool result, a turn or a summary held in the context.
#[derive(Clone, Debug, PartialEq)]
pub struct ContextItem {
    pub id: String,
    pub label: String,
    pub tokens: f64,
}

/// A part of the context and what it holds.
#[derive(Clone, Debug, PartialEq)]
pub struct ContextPart {
    pub id: ContextPartId,
    pub label: &'static str,
    pub tokens: f64,
    pub items: Vec<ContextItem>,
}

/// The window: its limit, the share held back for the answer and its
/// parts.
#[derive(Clone, Debug, PartialEq)]
pub struct ContextBudget {
    pub limit: f64,
    /// Held back for the model's answer: never filled by the context.
    pub reserve: f64,
    pub parts: Vec<ContextPart>,
}

/// How full the window is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextLevel {
    Room,
    Filling,
    Compact,
}

impl ContextLevel {
    pub const fn word(self) -> &'static str {
        match self {
            Self::Room => "Plenty of room",
            Self::Filling => "Filling up",
            Self::Compact => "Compact soon",
        }
    }

    pub const fn tone(self) -> &'static str {
        match self {
            Self::Room => "text-muted-foreground",
            Self::Filling => "text-foreground",
            Self::Compact => "text-warning-foreground",
        }
    }
}

/// Every word a level can show, so the widest one sets the width.
pub const LEVEL_LABELS: [&str; 3] = ["Plenty of room", "Filling up", "Compact soon"];

/// What a compaction folded: how many turns, into a summary of how many
/// tokens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Compaction {
    pub folded_turns: usize,
    pub summary_tokens: f64,
}

pub const CONTEXT_LIMIT: f64 = 200_000.0;

pub const CONTEXT_RESERVE: f64 = 16_000.0;

const FILLING_FROM: f64 = 0.6;

const COMPACT_FROM: f64 = 0.85;

/// The newest turns stay word for word after a compaction.
const KEPT_TURNS: usize = 2;

const SUMMARY_SHARE: f64 = 0.08;

const SYSTEM_ITEMS: [(&str, &str, f64); 2] = [
    ("system-prompt", "System prompt", 4_100.0),
    ("system-notes", "Saved notes", 2_100.0),
];

const TOOL_ITEMS: [(&str, &str, f64); 4] = [
    ("tool-search", "web_search results", 1_900.0),
    ("tool-page", "fetch_page result", 2_300.0),
    ("tool-sheet", "read_sheet rows", 2_600.0),
    ("tool-script", "run_script output", 1_800.0),
];

const FILE_ITEMS: [(&str, &str, f64); 4] = [
    ("file-invoices", "q3-invoices.xlsx", 21_400.0),
    ("file-contract", "brightmoor-contract.pdf", 18_600.0),
    ("file-pricing", "pricing-page.html", 9_800.0),
    ("file-notes", "vendor-notes.md", 3_100.0),
];

const TURN_TOKENS: [f64; 12] = [
    5_200.0, 7_400.0, 9_800.0, 6_100.0, 12_400.0, 8_300.0, 10_900.0, 7_700.0, 13_600.0, 9_200.0,
    11_800.0, 8_600.0,
];

/// How many turns the whole conversation has.
pub const TURN_COUNT: usize = TURN_TOKENS.len();

/// The look of the share held for the answer: a muted fill with a hatch.
pub fn reserve_style() -> String {
    let fill = "color-mix(in oklab, var(--muted-foreground) 8%, transparent)";
    let hatch = hatch_of("var(--muted-foreground)", 40.0);
    format!("background-color:{fill};background-image:{hatch}")
}

fn items_of(rows: &[(&str, &str, f64)]) -> Vec<ContextItem> {
    let items = rows.iter().map(|(id, label, tokens)| ContextItem {
        id: (*id).to_string(),
        label: (*label).to_string(),
        tokens: *tokens,
    });
    items.collect()
}

fn turn_of(index: usize, tokens: f64) -> ContextItem {
    let number = index + 1;
    ContextItem {
        id: format!("turn-{number}"),
        label: format!("Turn {number}"),
        tokens,
    }
}

/// Every turn of the conversation, in order.
pub fn all_turns() -> Vec<ContextItem> {
    let turns = TURN_TOKENS
        .iter()
        .enumerate()
        .map(|(index, tokens)| turn_of(index, *tokens));
    turns.collect()
}

pub fn sum_tokens(items: &[ContextItem]) -> f64 {
    let mut total = 0.0;
    for item in items {
        total += item.tokens;
    }
    total
}

pub fn used_tokens_of(budget: &ContextBudget) -> f64 {
    let mut total = 0.0;
    for part in &budget.parts {
        total += part.tokens;
    }
    total
}

pub fn free_tokens_of(budget: &ContextBudget) -> f64 {
    let used = used_tokens_of(budget);
    let free = budget.limit - budget.reserve - used;
    free.max(0.0)
}

pub fn share_of(tokens: f64, budget: &ContextBudget) -> f64 {
    tokens / budget.limit
}

pub fn percent_of(tokens: f64, budget: &ContextBudget) -> f64 {
    let share = share_of(tokens, budget);
    share * 100.0
}

pub fn level_of(budget: &ContextBudget) -> ContextLevel {
    let used = used_tokens_of(budget);
    let share = share_of(used, budget);
    if share < FILLING_FROM {
        return ContextLevel::Room;
    }
    if share <= COMPACT_FROM {
        return ContextLevel::Filling;
    }
    ContextLevel::Compact
}

/// The tokens of the turns a compaction folds away: every turn of the
/// conversation but the newest ones.
pub fn foldable_tokens_of(budget: &ContextBudget) -> f64 {
    let conversation = budget
        .parts
        .iter()
        .find(|part| part.id == ContextPartId::Conversation);
    let Some(conversation) = conversation else {
        return 0.0;
    };
    let has_foldable = conversation.items.len() > KEPT_TURNS;
    if !has_foldable {
        return 0.0;
    }
    let folded_count = conversation.items.len() - KEPT_TURNS;
    let folded = &conversation.items[..folded_count];
    sum_tokens(folded)
}

pub fn compaction_of(turns: &[ContextItem]) -> Option<Compaction> {
    let min_count = KEPT_TURNS + 2;
    let has_enough = turns.len() >= min_count;
    if !has_enough {
        return None;
    }
    let folded_turns = turns.len() - KEPT_TURNS;
    let folded = &turns[..folded_turns];
    let folded_tokens = sum_tokens(folded);
    let raw_summary = folded_tokens * SUMMARY_SHARE;
    let summary_hundreds = (raw_summary / 100.0).round();
    let summary_tokens = summary_hundreds * 100.0;
    Some(Compaction {
        folded_turns,
        summary_tokens,
    })
}

fn part_of(id: ContextPartId, label: &'static str, items: Vec<ContextItem>) -> ContextPart {
    let tokens = sum_tokens(&items);
    ContextPart {
        id,
        label,
        tokens,
        items,
    }
}

pub fn turn_count_of(count: usize) -> String {
    if count == 1 {
        return "1 turn".to_string();
    }
    format!("{count} turns")
}

/// The window for these turns, without the removed files, with the older
/// turns folded into a summary once a compaction landed.
pub fn budget_of(
    turns: &[ContextItem],
    removed_file_ids: &[String],
    compaction: Option<Compaction>,
) -> ContextBudget {
    let all_files = items_of(&FILE_ITEMS);
    let kept_files = all_files
        .into_iter()
        .filter(|file| !removed_file_ids.contains(&file.id));
    let files: Vec<ContextItem> = kept_files.collect();
    let folded_count = compaction.map_or(0, |compaction| compaction.folded_turns);
    let live_turns: Vec<ContextItem> = turns.iter().skip(folded_count).cloned().collect();
    let mut parts = vec![
        part_of(ContextPartId::System, "System", items_of(&SYSTEM_ITEMS)),
        part_of(ContextPartId::Tools, "Tools", items_of(&TOOL_ITEMS)),
        part_of(ContextPartId::Files, "Files", files),
    ];
    if let Some(compaction) = compaction {
        let turns_text = turn_count_of(compaction.folded_turns);
        let summary = ContextItem {
            id: "summary".to_string(),
            label: format!("Summary of {turns_text}"),
            tokens: compaction.summary_tokens,
        };
        parts.push(part_of(ContextPartId::Summary, "Summary", vec![summary]));
    }
    parts.push(part_of(
        ContextPartId::Conversation,
        "Conversation",
        live_turns,
    ));
    ContextBudget {
        limit: CONTEXT_LIMIT,
        reserve: CONTEXT_RESERVE,
        parts,
    }
}

pub fn compaction_line_of(compaction: Compaction) -> String {
    let turns = turn_count_of(compaction.folded_turns);
    let thousands = compaction.summary_tokens / 1000.0;
    format!("Folded {turns} into a {thousands:.1}k summary")
}

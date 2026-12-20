use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::words::words_of;

pub struct Workspace {
    pub name: &'static str,
    pub space: &'static str,
}

pub const WORKSPACE: Workspace = Workspace {
    name: "Corvale",
    space: "Growth",
};

pub struct Agent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

pub const RESEARCHER: Agent = Agent {
    name: "Researcher",
    series: SeriesSlot::Two,
};

pub struct Model {
    pub name: &'static str,
    pub brand: BrandSlug,
}

pub const MODEL: Model = Model {
    name: "Claude Sonnet",
    brand: BrandSlug::Claude,
};

pub const QUESTION: &str = "Why did onboarding completion drop in March?";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StepId {
    Plan,
    Search,
    Notes,
    Cohort,
    Issue,
    Check,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivityKind {
    Think,
    Search,
    Read,
}

pub struct ActivitySeed {
    pub id: StepId,
    pub kind: ActivityKind,
    pub title: &'static str,
    pub detail: &'static str,
    pub done_summary: &'static str,
    pub brand: Option<BrandSlug>,
    pub product: Option<&'static str>,
    pub usd: f64,
}

/// Invented documents and costs. The figures are illustrative.
pub const ACTIVITY: &[ActivitySeed] = &[
    ActivitySeed {
        id: StepId::Plan,
        kind: ActivityKind::Think,
        title: "Plan the research",
        detail: "Where the answer is likely to be written down",
        done_summary: "Product notes, the cohort review, the issue tracker",
        brand: None,
        product: None,
        usd: 0.004,
    },
    ActivitySeed {
        id: StepId::Search,
        kind: ActivityKind::Search,
        title: "Search the workspace",
        detail: "onboarding completion March",
        done_summary: "4 documents found, 3 worth reading",
        brand: None,
        product: None,
        usd: 0.006,
    },
    ActivitySeed {
        id: StepId::Notes,
        kind: ActivityKind::Read,
        title: "Read Onboarding redesign notes",
        detail: "A page of the Product space",
        done_summary: "Verification moved to step two on 4 March",
        brand: Some(BrandSlug::Notion),
        product: Some("Notion"),
        usd: 0.011,
    },
    ActivitySeed {
        id: StepId::Cohort,
        kind: ActivityKind::Read,
        title: "Read March cohort review",
        detail: "Six pages and one table",
        done_summary: "Completion went from 61% to 48%",
        brand: Some(BrandSlug::GoogleDocs),
        product: Some("Google Docs"),
        usd: 0.014,
    },
    ActivitySeed {
        id: StepId::Issue,
        kind: ActivityKind::Read,
        title: "Read ONB-142",
        detail: "An issue with 12 comments",
        done_summary: "Our email takes up to nine minutes at peak hours",
        brand: Some(BrandSlug::Linear),
        product: Some("Linear"),
        usd: 0.009,
    },
    ActivitySeed {
        id: StepId::Check,
        kind: ActivityKind::Think,
        title: "Check the figures",
        detail: "Each number against the cohort table",
        done_summary: "Every figure matches its source",
        brand: None,
        product: None,
        usd: 0.007,
    },
];

/// The seed of a step, or the first one for an unknown step.
pub fn seed_of(id: StepId) -> &'static ActivitySeed {
    let found = ACTIVITY.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&ACTIVITY[0])
}

pub struct Source {
    pub number: usize,
    pub title: &'static str,
    pub brand: BrandSlug,
    pub product: &'static str,
}

pub const SOURCES: &[Source] = &[
    Source {
        number: 1,
        title: "Onboarding redesign notes",
        brand: BrandSlug::Notion,
        product: "Notion",
    },
    Source {
        number: 2,
        title: "March cohort review",
        brand: BrandSlug::GoogleDocs,
        product: "Google Docs",
    },
    Source {
        number: 3,
        title: "ONB-142",
        brand: BrandSlug::Linear,
        product: "Linear",
    },
];

pub const MEMO_TITLE: &str = "Onboarding completion in March";

pub struct MemoSection {
    pub id: &'static str,
    pub heading: &'static str,
    pub text: &'static str,
}

pub const MEMO: &[MemoSection] = &[
    MemoSection {
        id: "changed",
        heading: "What changed",
        text: "On 4 March the email verification step moved from the end of onboarding to step two. Nothing else in the flow changed that week.",
    },
    MemoSection {
        id: "evidence",
        heading: "Evidence",
        text: "Completion fell from 61% in the February cohort to 48% in March. Most of the loss sits at step two, where 22% of new accounts now leave, against 6% before.",
    },
    MemoSection {
        id: "cause",
        heading: "Likely cause",
        text: "The verification email takes up to nine minutes to arrive at peak hours. People who wait more than two minutes rarely come back to finish.",
    },
    MemoSection {
        id: "next",
        heading: "Next steps",
        text: "Let people continue while the email is on its way, or move verification back to the end. Measure again with the first April cohort.",
    },
];

fn word_count_of(section: &MemoSection) -> usize {
    let words = words_of(section.text);
    words.len()
}

/// The number of words in the memo section at `index`.
pub fn section_words_of(index: usize) -> usize {
    word_count_of(&MEMO[index])
}

/// The number of words in the whole memo.
pub fn memo_words() -> usize {
    let counts = MEMO.iter().map(word_count_of);
    counts.sum()
}

pub const FOLDED_BY_DEMO: &str = "evidence";

const ANSWER: &str = "Completion dropped because email verification moved to step two on 4 March. [1] The March cohort finished at 48%, down from 61%, [2] and most people leave while they wait for an email that takes up to nine minutes at peak hours. [3] The memo beside this thread has the detail and two ways to fix it.";

#[derive(Clone, Debug, PartialEq)]
pub enum AnswerToken {
    Word(String),
    Cite(usize),
}

/// The source number of a `[n]` mark.
fn cited_number_of(piece: &str) -> Option<usize> {
    let opened = piece.strip_prefix('[')?;
    let digits = opened.strip_suffix(']')?;
    let has_digits = !digits.is_empty();
    let is_number = digits.chars().all(|character| character.is_ascii_digit());
    let is_cite = has_digits && is_number;
    if !is_cite {
        return None;
    }
    digits.parse().ok()
}

fn token_of(piece: String) -> AnswerToken {
    let Some(source) = cited_number_of(&piece) else {
        return AnswerToken::Word(piece);
    };
    AnswerToken::Cite(source)
}

/// The answer as words and citation marks.
pub fn answer_tokens() -> Vec<AnswerToken> {
    let pieces = words_of(ANSWER);
    let tokens = pieces.into_iter().map(token_of);
    tokens.collect()
}

pub struct Person {
    pub name: &'static str,
    pub role: &'static str,
}

pub const RECEIVERS: &[Person] = &[
    Person {
        name: "Mara Lindqvist",
        role: "Head of growth",
    },
    Person {
        name: "Jonas Weber",
        role: "Onboarding lead",
    },
    Person {
        name: "Imani Okoro",
        role: "Lifecycle marketing",
    },
];

pub const SHARED_LINE: &str = "Shared with Mara, Jonas and Imani. They can comment on the memo";

pub const KEPT_LINE: &str = "Not shared. The memo stays private to you";

pub const FOLLOW_UP_REPLY: &str =
    "This demonstration plays one scripted run. Replay it to watch it again.";

use ndekoui_dioxus::json::{JsonObject, JsonValue};

#[derive(PartialEq)]
pub struct Person {
    pub name: &'static str,
    pub role: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplyStatus {
    Thinking,
    Streaming,
    Done,
    Stopped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentKind {
    Document,
    Image,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Attachment {
    pub id: String,
    pub name: String,
    pub size: u64,
    pub kind: AttachmentKind,
}

#[derive(Clone, Debug, PartialEq)]
pub struct UserTurn {
    pub id: String,
    pub text: String,
    pub attachments: Vec<Attachment>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AssistantTurn {
    pub id: String,
    pub text: String,
    pub status: ReplyStatus,
}

/// A reply that reasons and calls its tools before it answers.
#[derive(Clone, Debug, PartialEq)]
pub struct ReasoningTurn {
    pub id: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatTurn {
    User(UserTurn),
    Assistant(AssistantTurn),
    Reasoning(ReasoningTurn),
}

impl ChatTurn {
    pub fn id(&self) -> &str {
        match self {
            Self::User(turn) => &turn.id,
            Self::Assistant(turn) => &turn.id,
            Self::Reasoning(turn) => &turn.id,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feedback {
    Helpful,
    NotHelpful,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelValue {
    Swift,
    Deep,
}

impl ModelValue {
    /// The value as the select holds it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Swift => "swift",
            Self::Deep => "deep",
        }
    }
}

pub struct Model {
    pub value: ModelValue,
    pub label: &'static str,
    pub hint: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageContext {
    pub title: &'static str,
    pub space: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Conversation {
    pub id: String,
    pub title: String,
    pub page: Option<PageContext>,
    pub turns: Vec<ChatTurn>,
    pub replies: &'static [&'static str],
    pub is_draft: bool,
}

/// How far the run has come, from 0 to `FINISHED_STEP`.
pub type RunStep = u8;

pub struct ScheduledStep {
    pub step: RunStep,
    pub at_ms: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToolCall {
    pub id: &'static str,
    pub r#type: &'static str,
    pub tool_call_id: &'static str,
    pub appears_at: RunStep,
    pub done_at: RunStep,
    pub input: JsonObject,
    pub output: JsonObject,
}

pub struct CitedSource {
    pub href: &'static str,
    pub title: &'static str,
    pub description: &'static str,
}

pub const PRODUCT_NAME: &str = "Quillstone";

pub const READER: Person = Person {
    name: "Amara Diallo",
    role: "People team",
};

pub const MODELS: [Model; 2] = [
    Model {
        value: ModelValue::Swift,
        label: "Quill Swift",
        hint: "Quick drafts and rewrites",
    },
    Model {
        value: ModelValue::Deep,
        label: "Quill Deep",
        hint: "Careful edits on long pages",
    },
];

/// The model a select value names, if it names one.
pub fn model_value_of(value: &str) -> Option<ModelValue> {
    let found = MODELS.iter().find(|model| model.value.as_str() == value);
    found.map(|model| model.value)
}

pub const SUGGESTIONS: [&str; 3] = [
    "Summarise this page in five lines",
    "Rewrite the intro for new hires",
    "Turn my meeting notes into a checklist",
];

pub const MAX_FILES: usize = 4;

pub const MAX_BYTES: u64 = 10 * 1024 * 1024;

pub const THINKING_MS: u64 = 700;

pub const WORD_DELAY_MS: u32 = 45;

pub const NEW_CHAT_TITLE: &str = "New chat";

pub const TITLE_WORD_LIMIT: usize = 6;

pub const NEW_CHAT_REPLIES: &[&str] = &[
    "Here is a first draft. I kept your headings, put the open questions at the end and marked the two places where the notes disagree.\n\nTell me which part to expand and I will rework only that one.",
    "Done. It is shorter now and every sentence starts with what the reader does. The earlier version stays in the page history if you want to compare.",
];

pub const QUESTION: &str =
    "Check the API reference against the changelog and tell me what changed in 2.4";

const ONBOARDING_REPLIES: &[&str] = &[
    "A title that says what the page is for: \"Your first two weeks at Fernhill\". It matches how the other guides in People team are named, and it reads well in search.\n\nI can also write a one-line summary under it, so the link preview in chat says something useful.",
    "Done. The buddy paragraph is now second, since it is what most new people ask about, and the history of the office is a single sentence that links to the About page.\n\nThe intro fits on one phone screen now. The rest of the guide is unchanged.",
    "Three sections repeat the same advice about the calendar: Day one, Meetings and Tools. I would keep it in Meetings and link to it from the other two.\n\nWant me to make that change and leave a comment for Jonas, who owns the Tools section?",
];

const API_REPLIES: &[&str] = &[
    "I drafted the four edits as suggestions on the API reference: the cursor parameter on /documents, the new limit for workspace tokens, the DELETE endpoint for comments and the removal of archived=true on /spaces.\n\nWhoever owns the page can accept them one by one.",
    "The 2.4 entry of the changelog says nothing about webhooks, and the reference lists no change there either, so that part is up to date.\n\nI can run the same check on 2.3 if you want the whole year.",
];

fn onboarding_turns() -> Vec<ChatTurn> {
    vec![
        ChatTurn::User(UserTurn {
            id: "turn-1".to_string(),
            text: "The intro of the onboarding guide runs long. Can you tighten it without losing the part about buddies?".to_string(),
            attachments: Vec::new(),
        }),
        ChatTurn::Assistant(AssistantTurn {
            id: "turn-2".to_string(),
            status: ReplyStatus::Done,
            text: "Here is a tighter intro, down from 182 words to 74:\n\nWelcome to Fernhill. Your first two weeks are about meeting people, not shipping. Each new teammate gets a buddy who has been here at least a year. They book your first coffee and answer the questions you would rather not ask in a channel.\n\nI moved the paragraph on laptops and accounts to the Setup section, where people already look for it.".to_string(),
        }),
    ]
}

fn api_turns() -> Vec<ChatTurn> {
    vec![
        ChatTurn::User(UserTurn {
            id: "api-1".to_string(),
            text: QUESTION.to_string(),
            attachments: Vec::new(),
        }),
        ChatTurn::Reasoning(ReasoningTurn {
            id: "api-2".to_string(),
        }),
    ]
}

pub fn seed_conversations() -> Vec<Conversation> {
    vec![
        Conversation {
            id: "onboarding".to_string(),
            title: "Tighten the onboarding intro".to_string(),
            page: Some(PageContext {
                title: "Onboarding guide",
                space: "People team",
            }),
            is_draft: false,
            turns: onboarding_turns(),
            replies: ONBOARDING_REPLIES,
        },
        Conversation {
            id: "api-changes".to_string(),
            title: "What changed in 2.4".to_string(),
            page: Some(PageContext {
                title: "API reference",
                space: "Engineering",
            }),
            is_draft: false,
            turns: api_turns(),
            replies: API_REPLIES,
        },
    ]
}

pub const FINISHED_STEP: RunStep = 5;

pub const RUN_SCHEDULE: [ScheduledStep; 5] = [
    ScheduledStep {
        step: 1,
        at_ms: 500,
    },
    ScheduledStep {
        step: 2,
        at_ms: 1700,
    },
    ScheduledStep {
        step: 3,
        at_ms: 2000,
    },
    ScheduledStep {
        step: 4,
        at_ms: 3400,
    },
    ScheduledStep {
        step: 5,
        at_ms: 4000,
    },
];

pub const REASONING: &str = "The API reference was last edited on 12 March, before 2.4 shipped, so it is probably behind. I will find the 2.4 entry in the changelog first, then read the parts of the API reference it touches: pagination, rate limits and the comment endpoints.";

pub const THOUGHT_LABEL: &str = "Thought for 4 seconds";

pub const ANSWER: &str = "Three changes from 2.4 are missing from the API reference:\n\n1. **Pagination** on `/documents` moved from `page` to `cursor`.\n2. Workspace tokens now get 120 requests a minute instead of 60.\n3. `DELETE /comments/{id}` is new and not listed yet.\n\nThe reference also still documents `archived=true` on `/spaces`, which 2.4 removed. I can draft the edits as suggestions on the page.";

pub const REASONING_WORD_MS: u32 = 55;

fn member(key: &str, value: impl Into<JsonValue>) -> (String, JsonValue) {
    (key.to_string(), value.into())
}

fn texts(values: &[&str]) -> JsonValue {
    let items: Vec<JsonValue> = values.iter().map(|value| JsonValue::from(*value)).collect();
    JsonValue::Array(items)
}

pub fn tool_calls() -> [ToolCall; 2] {
    [
        ToolCall {
            id: "search",
            r#type: "search_pages",
            tool_call_id: "call_7hq2",
            appears_at: 1,
            done_at: 2,
            input: vec![
                member("query", "changelog 2.4"),
                member("space", "Engineering"),
            ],
            output: vec![
                member("matches", 3),
                member("best", "Changelog / 2.4"),
                member("updated", "2026-10-21"),
            ],
        },
        ToolCall {
            id: "read",
            r#type: "read_page",
            tool_call_id: "call_9kd4",
            appears_at: 3,
            done_at: 4,
            input: vec![
                member("page", "API reference"),
                member("sections", texts(&["Pagination", "Rate limits"])),
            ],
            output: vec![
                member("words", 1240),
                member("lastEdited", "2026-03-12"),
                member("endpoints", texts(&["/documents", "/spaces", "/comments"])),
            ],
        },
    ]
}

pub const SOURCES: [CitedSource; 3] = [
    CitedSource {
        href: "https://docs.quillstone.example/engineering/changelog#2-4",
        title: "Changelog, 2.4",
        description: "Cursor pagination, higher limits for workspace tokens and comment deletion.",
    },
    CitedSource {
        href: "https://docs.quillstone.example/engineering/api-reference",
        title: "API reference",
        description: "Endpoints, parameters and errors of the public API, last edited in March.",
    },
    CitedSource {
        href: "https://docs.quillstone.example/engineering/rate-limits",
        title: "Rate limits",
        description: "How requests are counted per token and what happens past the limit.",
    },
];

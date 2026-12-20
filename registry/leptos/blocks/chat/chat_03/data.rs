use ndekoui_leptos::json::{JsonObject, JsonValue};

/// How far the run has come, from 0 to `FINISHED_STEP`.
pub type RunStep = u8;

pub const FINISHED_STEP: RunStep = 5;

pub struct ScheduledStep {
    pub step: RunStep,
    pub at_ms: u64,
}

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

pub struct Person {
    pub name: &'static str,
}

pub const ASKER: Person = Person {
    name: "Jonas Weber",
};

pub const QUESTION: &str =
    "Check the API reference against the changelog and tell me what changed in 2.4";

pub const REASONING: &str = "The API reference was last edited on 12 March, before 2.4 shipped, so it is probably behind. I will find the 2.4 entry in the changelog first, then read the parts of the API reference it touches: pagination, rate limits and the comment endpoints.";

pub const THOUGHT_LABEL: &str = "Thought for 4 seconds";

pub const ANSWER: &str = "Three changes from 2.4 are missing from the API reference:\n\n1. **Pagination** on `/documents` moved from `page` to `cursor`.\n2. Workspace tokens now get 120 requests a minute instead of 60.\n3. `DELETE /comments/{id}` is new and not listed yet.\n\nThe reference also still documents `archived=true` on `/spaces`, which 2.4 removed. I can draft the edits as suggestions on the page.";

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

pub const REASONING_WORD_MS: u32 = 55;

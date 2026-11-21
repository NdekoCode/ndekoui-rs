//! The demo of `chat-tool`, as `app/kit/_demos/chat-demos.tsx` draws it in
//! ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::json::JsonValue;

use crate::components::ui::chat_tool::{Tool, ToolPart, ToolState};

fn search_call() -> ToolPart {
    let input = vec![("query".to_string(), JsonValue::from("pagination 2.4"))];
    let output = vec![
        ("matches".to_string(), JsonValue::from(3)),
        (
            "top".to_string(),
            JsonValue::from("API reference, Pagination"),
        ),
    ];
    ToolPart {
        r#type: "search_docs".to_string(),
        state: ToolState::OutputAvailable,
        input: Some(input),
        output: Some(output),
        tool_call_id: Some("call_7f2a".to_string()),
        error_text: None,
    }
}

fn draft_call() -> ToolPart {
    let input = vec![
        ("page".to_string(), JsonValue::from("API reference")),
        ("section".to_string(), JsonValue::from("Pagination")),
    ];
    ToolPart {
        r#type: "draft_edit".to_string(),
        state: ToolState::InputAvailable,
        input: Some(input),
        ..ToolPart::default()
    }
}

fn fetch_call() -> ToolPart {
    let input = vec![(
        "url".to_string(),
        JsonValue::from("https://docs.example.com/limits"),
    )];
    let error_text = "The page answered 404. Check the address and try again.";
    ToolPart {
        r#type: "fetch_page".to_string(),
        state: ToolState::OutputError,
        input: Some(input),
        error_text: Some(error_text.to_string()),
        ..ToolPart::default()
    }
}

/// A call that answered and stands open, one that runs and one that failed.
#[component]
pub fn ToolDemo() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-md flex-col gap-2">
            <Tool tool_part=search_call() default_open=true />
            <Tool tool_part=draft_call() />
            <Tool tool_part=fetch_call() />
        </div>
    }
}

/// Draws the demo on its tile and its full page.
pub fn render() -> AnyView {
    view! { <ToolDemo /> }.into_any()
}

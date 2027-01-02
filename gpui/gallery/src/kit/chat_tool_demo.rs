use ndekoui_gpui::json::JsonValue;
use ndekoui_gpui::prelude::*;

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

pub struct ToolDemo {
    key: Key,
}

component!(ToolDemo);
ndekoui_gpui::default_new!(ToolDemo);

#[allow(dead_code)]
impl ToolDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ToolDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(28.0))
                    .flex_col()
                    .gap_2(),
            )
            .child(Tool::new().tool_part(search_call()).default_open(true))
            .child(Tool::new().tool_part(draft_call()))
            .child(Tool::new().tool_part(fetch_call()))
    }
}

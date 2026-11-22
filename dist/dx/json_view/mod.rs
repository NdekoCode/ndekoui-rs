//! A value printed as `JSON.stringify(value, null, 2)` writes it, each piece
//! tinted by what it is: keys, strings, numbers, literals and marks.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::json::{JsonTokenKind, JsonValue};
#[allow(unused_imports, reason = "a project uses only some of them")]
pub use ndekoui_dioxus::json::{json_text_of, json_tokens_of};

const JSON_VIEW: &str = "bg-foreground/[0.03] dark:bg-foreground/[0.05] overflow-x-auto rounded-lg p-2.5 font-mono text-xs leading-relaxed";

/// `TOKEN_CLASS`: the tint of each kind of piece.
const fn token_class_of(kind: JsonTokenKind) -> &'static str {
    match kind {
        JsonTokenKind::Key => "text-foreground",
        JsonTokenKind::String => "text-primary-ink",
        JsonTokenKind::Number => "text-muted-foreground",
        JsonTokenKind::Literal => "text-muted-foreground",
        JsonTokenKind::Mark => "text-muted-foreground/60",
        JsonTokenKind::Space => "",
    }
}

/// `value` as JSON, tinted piece by piece. No value prints nothing.
#[component]
pub fn JsonView(value: Option<JsonValue>, #[props(into)] class: Option<String>) -> Element {
    let source = json_text_of(value.as_ref());
    let tokens = json_tokens_of(&source);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[JSON_VIEW, &caller_classes]);

    rsx! {
        pre { class: classes,
            code {
                for (index, token) in tokens.into_iter().enumerate() {
                    span { key: "{index}", class: token_class_of(token.kind), "{token.text}" }
                }
            }
        }
    }
}

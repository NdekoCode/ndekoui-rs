//! A value printed as `JSON.stringify(value, null, 2)` writes it, each piece
//! tinted by what it is: keys, strings, numbers, literals and marks.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::json::{JsonToken, JsonTokenKind, JsonValue};
#[allow(unused_imports, reason = "a project uses only some of them")]
pub use ndekoui_leptos::json::{json_text_of, json_tokens_of};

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

fn token_view(token: JsonToken) -> impl IntoView {
    let class = token_class_of(token.kind);
    view! { <span class=class>{token.text}</span> }
}

/// The pieces of `value`'s text, each in its tinted span.
fn tokens_view(value: Option<JsonValue>) -> impl IntoView {
    let source = json_text_of(value.as_ref());
    let tokens = json_tokens_of(&source);
    let spans = tokens.into_iter().map(token_view);
    spans.collect_view()
}

/// `value` as JSON, tinted piece by piece. No value prints nothing.
#[component]
pub fn JsonView(
    #[prop(into)] value: MaybeProp<JsonValue>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[JSON_VIEW, &caller_classes])
    };

    view! {
        <pre class=classes>
            <code>{move || tokens_view(value.get())}</code>
        </pre>
    }
}

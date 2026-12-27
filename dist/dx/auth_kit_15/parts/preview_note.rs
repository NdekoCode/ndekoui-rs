use dioxus::prelude::*;

const NOTE: &str =
    "bg-foreground/[0.03] text-muted-foreground rounded-lg px-3 py-2 text-xs text-pretty";

#[component]
pub fn PreviewNote(#[props(into)] text: String, #[props(into)] secret: Option<String>) -> Element {
    rsx! {
        p { class: NOTE,
            "{text}"
            if let Some(secret) = secret {
                " "
                span { class: "text-foreground font-medium whitespace-nowrap tabular-nums", "{secret}" }
            }
        }
    }
}

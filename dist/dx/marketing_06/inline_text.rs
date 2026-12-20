use dioxus::prelude::*;

const CODE: &str = "bg-foreground/[0.06] rounded-[5px] px-1.5 py-0.5 font-mono text-[0.85em]";

fn piece_of(index: usize, piece: &'static str) -> Element {
    let is_code = index % 2 == 1;
    if is_code {
        return rsx! {
            code { key: "{index}", class: CODE, "{piece}" }
        };
    }
    rsx! {
        span { key: "{index}", "{piece}" }
    }
}

/// Words between backticks are code.
#[component]
pub fn InlineText(text: &'static str) -> Element {
    let pieces = text.split('`').enumerate();
    rsx! {
        for (index, piece) in pieces {
            {piece_of(index, piece)}
        }
    }
}

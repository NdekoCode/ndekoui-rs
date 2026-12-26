use dioxus::prelude::*;

use super::model::code::{Tone, pieces_of};

fn tone_class_of(tone: Tone) -> &'static str {
    match tone {
        Tone::Plain => "text-white",
        Tone::Soft => "text-[#a7a7a7]",
    }
}

#[component]
pub fn CssLines(#[props(into)] css: String) -> Element {
    let lines = css.trim_end().lines().map(pieces_of);
    rsx! {
        pre { class: "font-mono text-white", tabindex: "0",
            code {
                for pieces in lines {
                    span { class: "line",
                        for (tone , text) in pieces {
                            span { class: tone_class_of(tone), "{text}" }
                        }
                    }
                    "\n"
                }
            }
        }
    }
}

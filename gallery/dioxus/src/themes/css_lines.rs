//! A stylesheet as code, as `css-lines.tsx` tints it: names and punctuation
//! in the text colour, values one step back. The presets' stylesheets, which
//! ndekoui highlights on its server in the same two tones, are drawn by it
//! too.

use dioxus::prelude::*;

use super::model::code::{Tone, pieces_of};

/// The two tones of ndekoui's code theme, on a surface that is always dark.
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

//! A stylesheet as code, as `css-lines.tsx` tints it: names and punctuation
//! in the text colour, values one step back. The presets' stylesheets, which
//! ndekoui highlights on its server in the same two tones, are drawn by it
//! too.

use leptos::prelude::*;

use super::model::code::{Piece, Tone, pieces_of};

/// The two tones of ndekoui's code theme, on a surface that is always dark.
fn tone_class_of(tone: Tone) -> &'static str {
    match tone {
        Tone::Plain => "text-white",
        Tone::Soft => "text-[#a7a7a7]",
    }
}

fn piece_view(piece: Piece) -> impl IntoView {
    let (tone, text) = piece;
    view! { <span class=tone_class_of(tone)>{text}</span> }
}

fn line_view(line: &str) -> impl IntoView + use<> {
    let pieces = pieces_of(line).into_iter().map(piece_view);
    let pieces = pieces.collect_view();
    view! {
        <span class="line">{pieces}</span>
        "\n"
    }
}

#[component]
pub fn CssLines(#[prop(into)] css: Signal<String>) -> impl IntoView {
    let lines = move || {
        let css = css.get();
        css.trim_end().lines().map(line_view).collect_view()
    };
    view! {
        <pre class="font-mono text-white" tabindex="0">
            <code>{lines}</code>
        </pre>
    }
}

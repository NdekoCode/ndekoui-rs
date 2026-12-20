//! One paragraph about the library, lit word by word as it scrolls through
//! the screen, as `app/_home/statement.tsx` draws it. A page script lights
//! the words, so scrolling asks nothing of Rust.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CodeIcon, CommandIcon};

use crate::site::page_events::use_page_events;

const STATEMENT_ID: &str = "home-statement";

/// Lights the words of the paragraph whose id it receives, until it receives
/// `null`. The first word lights as the paragraph's top reaches 85% of the
/// window, and the last one as its bottom reaches 60%. With reduced motion
/// every word stays lit.
const LIGHT_WORDS: &str = r#"
const startsAt = 0.85;
const endsAt = 0.6;
const dimOpacity = 0.14;
const clampShare = (value) => Math.min(1, Math.max(0, value));

const paragraph = document.getElementById(await dioxus.recv());
if (paragraph === null) {
  return;
}
const words = Array.from(paragraph.children);
const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
const progressOf = () => {
  const bounds = paragraph.getBoundingClientRect();
  const start = window.innerHeight * startsAt;
  const end = window.innerHeight * endsAt;
  const distance = start - end + bounds.height;
  return clampShare((start - bounds.top) / distance);
};
const paint = () => {
  if (reducedMotion.matches) {
    for (const word of words) {
      word.style.opacity = "";
    }
    return;
  }
  const position = progressOf() * words.length;
  words.forEach((word, index) => {
    const lit = clampShare(position - index);
    word.style.opacity = dimOpacity + (1 - dimOpacity) * lit;
  });
};
paint();
window.addEventListener("scroll", paint, { passive: true });
window.addEventListener("resize", paint);
reducedMotion.addEventListener("change", paint);
await dioxus.recv();
window.removeEventListener("scroll", paint);
window.removeEventListener("resize", paint);
reducedMotion.removeEventListener("change", paint);
"#;

const STRONG: &str = "text-foreground";

const SOFT: &str = "text-muted-foreground";

const STATEMENT_TEXT: &str = "mx-auto max-w-4xl text-center text-2xl leading-[1.3] font-medium text-balance sm:text-4xl lg:text-5xl lg:leading-[1.2]";

#[derive(Clone)]
enum Token {
    Word { word: String, tone: &'static str },
    Icons,
}

fn words_of(text: &str, tone: &'static str) -> Vec<Token> {
    let words = text.split(' ').map(|word| Token::Word {
        word: word.to_string(),
        tone,
    });
    words.collect()
}

fn tokens_of(component_phrase: &str, blocks: &str, templates: &str) -> Vec<Token> {
    let contents = format!("a library of {component_phrase}, {blocks} and {templates}");
    let parts = [
        words_of("ndekoui is", SOFT),
        words_of(&contents, STRONG),
        vec![Token::Icons],
        words_of("for Leptos, Dioxus and Tailwind CSS. Developers", SOFT),
        words_of("copy the full source,", STRONG),
        words_of("or let", SOFT),
        words_of("their AI editor pull it in", STRONG),
        words_of("through MCP. Every piece", SOFT),
        words_of("moves when its state changes,", STRONG),
        words_of("so the work left is making it yours.", SOFT),
    ];
    parts.concat()
}

#[component]
fn IconPill() -> Element {
    rsx! {
        span { class: "bg-foreground/[0.06] mx-1 inline-flex translate-y-[-0.08em] items-center gap-3 rounded-full px-4 py-2 align-middle text-[0.62em]",
            CodeIcon { class: "size-[1.15em]" }
            CommandIcon { class: "size-[1.15em]" }
        }
    }
}

fn token_view_of(token: Token) -> Element {
    match token {
        Token::Icons => rsx! {
            span { class: "inline-block", IconPill {} }
        },
        Token::Word { word, tone } => rsx! {
            span { class: tone, "{word} " }
        },
    }
}

#[component]
pub fn Statement(component_phrase: String, blocks: String, templates: String) -> Element {
    let light = use_page_events(LIGHT_WORDS, |(): ()| {});
    // Effects run once the paragraph is on the page.
    use_effect(move || {
        let _ = light.send(STATEMENT_ID);
    });
    let tokens = tokens_of(&component_phrase, &blocks, &templates);
    rsx! {
        p { id: STATEMENT_ID, class: STATEMENT_TEXT,
            for token in tokens {
                {token_view_of(token)}
            }
        }
    }
}

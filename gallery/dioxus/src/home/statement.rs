use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CodeIcon, CommandIcon};

use crate::site::framework_switch::FrameworkMark;
use crate::site::frameworks::Framework;
use crate::site::page_events::use_page_events;

const STATEMENT_ID: &str = "home-statement";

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

const STATEMENT_TEXT: &str = "mx-auto max-w-4xl text-center text-[1.75rem] leading-[1.25] font-semibold tracking-[-0.03em] text-balance sm:text-4xl lg:text-5xl lg:leading-[1.18]";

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

fn tokens() -> Vec<Token> {
    let parts = [
        words_of("One design language", STRONG),
        vec![Token::Icons],
        words_of("for Leptos, Dioxus, GPUI and Tailwind CSS,", SOFT),
        words_of("yours to copy", STRONG),
        words_of("or to ask", SOFT),
        words_of("your editor for.", STRONG),
    ];
    parts.concat()
}

#[component]
fn IconPill() -> Element {
    rsx! {
        span { class: "bg-foreground/[0.06] mx-1 inline-flex translate-y-[-0.08em] items-center gap-3 rounded-full px-4 py-2 align-middle text-[0.62em] [&_img]:size-[1.15em]",
            FrameworkMark { framework: Framework::Leptos }
            FrameworkMark { framework: Framework::Dioxus }
            FrameworkMark { framework: Framework::Gpui }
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
pub fn Statement() -> Element {
    let light = use_page_events(LIGHT_WORDS, |(): ()| {});
    use_effect(move || {
        let _ = light.send(STATEMENT_ID);
    });
    let tokens = tokens();
    rsx! {
        p { id: STATEMENT_ID, class: STATEMENT_TEXT,
            for token in tokens {
                {token_view_of(token)}
            }
        }
    }
}

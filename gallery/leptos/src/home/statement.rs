//! One paragraph about the library, lit word by word as it scrolls through
//! the screen, as `app/_home/statement.tsx` draws it.

use leptos::ev;
use leptos::html::P;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CodeIcon, CommandIcon};
use ndekoui_leptos::use_prefers_reduced_motion;
use web_sys::Element;

/// The first word lights as the paragraph's top reaches this share of the
/// window, and the last one as its bottom reaches the other.
const STARTS_AT: f64 = 0.85;

const ENDS_AT: f64 = 0.6;

const DIM_OPACITY: f64 = 0.14;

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

fn window_height() -> f64 {
    let height = window().inner_height().ok();
    let height = height.and_then(|height| height.as_f64());
    height.unwrap_or_default()
}

/// How far the paragraph has scrolled between its two marks, from 0 to 1.
fn progress_of(paragraph: &Element) -> f64 {
    let bounds = paragraph.get_bounding_client_rect();
    let height = window_height();
    let start = height * STARTS_AT;
    let end = height * ENDS_AT;
    let distance = start - end + bounds.height();
    let travelled = start - bounds.top();
    let progress = travelled / distance;
    progress.clamp(0.0, 1.0)
}

/// Each word lights over its own share of the way.
fn opacity_of(progress: f64, index: usize, total: usize) -> f64 {
    let position = progress * total as f64;
    let lit = position - index as f64;
    let lit = lit.clamp(0.0, 1.0);
    let range = 1.0 - DIM_OPACITY;
    DIM_OPACITY + range * lit
}

#[component]
fn IconPill() -> impl IntoView {
    view! {
        <span class="bg-foreground/[0.06] mx-1 inline-flex translate-y-[-0.08em] items-center gap-3 rounded-full px-4 py-2 align-middle text-[0.62em]">
            <CodeIcon class="size-[1.15em]" />
            <CommandIcon class="size-[1.15em]" />
        </span>
    }
}

fn token_view_of(token: Token, opacity: impl Fn() -> Option<String> + Send + 'static) -> AnyView {
    match token {
        Token::Icons => view! {
            <span style:opacity=opacity class="inline-block">
                <IconPill />
            </span>
        }
        .into_any(),
        Token::Word { word, tone } => view! {
            <span style:opacity=opacity class=tone>
                {word}
                " "
            </span>
        }
        .into_any(),
    }
}

#[component]
pub fn Statement(component_phrase: String, blocks: String, templates: String) -> impl IntoView {
    let paragraph = NodeRef::<P>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let progress = RwSignal::new(0.0_f64);
    let read_progress = move || {
        let Some(element) = paragraph.get_untracked() else {
            return;
        };
        progress.set(progress_of(&element));
    };
    Effect::new(move |_| {
        if should_reduce_motion.get() {
            return;
        }
        read_progress();
        let on_scroll = window_event_listener(ev::scroll, move |_| read_progress());
        let on_resize = window_event_listener(ev::resize, move |_| read_progress());
        on_cleanup(move || {
            on_scroll.remove();
            on_resize.remove();
        });
    });
    let tokens = tokens_of(&component_phrase, &blocks, &templates);
    let total = tokens.len();
    let words = tokens.into_iter().enumerate().map(|(index, token)| {
        let opacity = move || {
            if should_reduce_motion.get() {
                return None;
            }
            let opacity = opacity_of(progress.get(), index, total);
            Some(opacity.to_string())
        };
        token_view_of(token, opacity)
    });
    view! {
        <p node_ref=paragraph class=STATEMENT_TEXT>
            {words.collect_view()}
        </p>
    }
}

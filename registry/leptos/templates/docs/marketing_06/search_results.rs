use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::lib::words::noun_of;

use super::search::{MarkedPart, SearchResult, marked_parts_of, search_of, words_of};

/// A mark keeps the browser's yellow unless its background is set.
const MARK: &str = "bg-primary/15 text-foreground rounded-[3px]";

const CLEAR: &str =
    "text-primary-ink rounded-sm text-xs font-medium underline-offset-4 hover:underline";

const RESULT: &str = "hover:bg-foreground/[0.04] flex flex-col gap-0.5 rounded-lg px-2 py-2 text-start transition-colors duration-100";

/// What the results show: nothing before a word is typed, a way out when no page matches, or the
/// list.
#[derive(Clone, Copy, PartialEq)]
enum Shown {
    Nothing,
    NoMatch,
    Results,
}

fn shown_of(has_words: bool, has_results: bool) -> Shown {
    if !has_words {
        return Shown::Nothing;
    }
    if !has_results {
        return Shown::NoMatch;
    }
    Shown::Results
}

fn part_of(part: MarkedPart) -> AnyView {
    if part.is_match {
        return view! { <mark class=MARK>{part.text}</mark> }.into_any();
    }
    view! { <span>{part.text}</span> }.into_any()
}

/// The text with each searched word marked.
#[component]
fn Marked(text: String, words: Vec<String>) -> impl IntoView {
    let parts = marked_parts_of(&text, &words);
    let views = parts.into_iter().map(part_of);
    views.collect_view()
}

fn href_of(result: &SearchResult) -> String {
    let entry = &result.entry;
    let page_id = entry.page_id.id();
    let Some(heading_id) = entry.heading_id else {
        return format!("#{page_id}");
    };
    format!("#{page_id}-{heading_id}")
}

fn result_row_of(
    index: usize,
    result: SearchResult,
    words: &[String],
    pressed: Signal<Option<&'static str>>,
    on_open: Callback<SearchResult>,
) -> impl IntoView + use<> {
    let href = href_of(&result);
    let control = format!("result-{index}");
    let class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(control.as_str());
        let pressed_look = pressed_quiet_of(is_pressed);
        cn(&[RESULT, FOCUS_RING, pressed_look])
    });
    let title = result.entry.title.to_string();
    let crumb = result.entry.crumb.clone();
    let snippet = result.snippet.clone();
    let title_words = words.to_vec();
    let snippet_words = words.to_vec();
    let open = move |event: MouseEvent| {
        event.prevent_default();
        on_open.run(result.clone());
    };
    view! {
        <li>
            <a href=href on:click=open class=class>
                <span class="text-[13px] leading-5 font-medium">
                    <Marked text=title words=title_words />
                </span>
                <span class="text-muted-foreground text-xs">{crumb}</span>
                <span class="text-muted-foreground text-xs leading-5 text-pretty">
                    <Marked text=snippet words=snippet_words />
                </span>
            </a>
        </li>
    }
}

fn no_match_of(query: Signal<String>, on_clear: Callback<()>) -> AnyView {
    let empty_line = move || {
        let typed = query.with(|query| query.trim().to_string());
        format!("No page holds “{typed}”.")
    };
    let class = cn(&[CLEAR, FOCUS_RING]);
    let clear = move |_: MouseEvent| on_clear.run(());
    view! {
        <div class="flex flex-col items-start gap-2">
            <p class="text-muted-foreground text-[13px] text-pretty">{empty_line}</p>
            <button type="button" on:click=clear class=class>
                "Clear the search"
            </button>
        </div>
    }
    .into_any()
}

fn results_of(
    results: Memo<Vec<SearchResult>>,
    words: Memo<Vec<String>>,
    pressed: Signal<Option<&'static str>>,
    on_open: Callback<SearchResult>,
) -> AnyView {
    let count = Signal::derive(move || results.with(Vec::len) as f64);
    let noun = move || {
        let count = results.with(Vec::len);
        noun_of(count, "result", None)
    };
    let rows = move || {
        let words = words.get();
        let results = results.get();
        let indexed = results.into_iter().enumerate();
        let rows =
            indexed.map(|(index, result)| result_row_of(index, result, &words, pressed, on_open));
        rows.collect_view()
    };
    view! {
        <div class="flex flex-col gap-1.5">
            <p class="text-muted-foreground flex items-baseline gap-1 px-2 text-xs">
                <MotionNumber value=count />
                {noun}
            </p>
            <ul aria-label="Search results" class="flex flex-col">
                {rows}
            </ul>
        </div>
    }
    .into_any()
}

/// The pages and sections that hold every typed word, best first, each with the words marked in
/// its title and in a snippet of its text.
#[component]
pub fn SearchResults(
    #[prop(into)] query: Signal<String>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_open: Callback<SearchResult>,
    on_clear: Callback<()>,
) -> impl IntoView {
    let words = Memo::new(move |_| query.with(|query| words_of(query)));
    let results = Memo::new(move |_| query.with(|query| search_of(query)));
    let shown = Memo::new(move |_| {
        let has_words = words.with(|words| !words.is_empty());
        let has_results = results.with(|results| !results.is_empty());
        shown_of(has_words, has_results)
    });
    move || match shown.get() {
        Shown::Nothing => ().into_any(),
        Shown::NoMatch => no_match_of(query, on_clear),
        Shown::Results => results_of(results, words, pressed, on_open),
    }
}

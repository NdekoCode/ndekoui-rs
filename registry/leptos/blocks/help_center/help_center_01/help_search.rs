use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{EventTarget, HtmlElement, Node};
use ndekoui_leptos::icons::{ArrowRightIcon, SearchIcon};
use ndekoui_leptos::motion::{
    PresenceMotion, Target, Transition, TravelGroup, use_presence, use_travel, use_travel_group,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::{EASE_OUT_STRONG, spring_of};
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;

use super::data::{Article, CATEGORIES, SITE};
use super::matching::{MarkedPart, marked_parts_of, words_of};

const LIST_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

const LIST_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.97),
    ..Target::NONE
};

const LIST_FADED: Target = Target {
    opacity: Some(0.0),
    scale: Some(1.0),
    ..Target::NONE
};

const LIST_ARRIVE: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const LIST_LEAVE: Transition = Transition::tween(0.1, EASE_OUT_STRONG);

const KEY_MOTION: &str = "transition-[scale] duration-150";

const LIST: &str =
    "surface-raised absolute inset-x-0 top-full z-20 mt-2 flex origin-top flex-col rounded-xl p-1";

const OPTION: &str = "relative isolate flex min-h-11 flex-col justify-center gap-0.5 rounded-lg px-3 py-1.5 outline-none";

const ALL_RESULTS: &str =
    "text-primary-ink inline-flex items-center gap-1 rounded-sm text-xs font-medium";

const NO_MATCH: &str =
    "No article mentions these words yet. Try another word, or write to us below.";

fn list_start_of(should_reduce_motion: bool) -> Target {
    if should_reduce_motion {
        return LIST_FADED;
    }
    LIST_HIDDEN
}

fn list_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let start = list_start_of(should_reduce_motion);
    PresenceMotion {
        initial: start,
        animate: LIST_SHOWN,
        exit: start,
        transition: LIST_ARRIVE,
        delay: 0.0,
        exit_transition: LIST_LEAVE,
        exit_delay: 0.0,
    }
}

fn option_id_of(list_id: &str, index: i32) -> String {
    format!("{list_id}-{index}")
}

fn active_id_of(list_id: &str, active_index: i32, is_listed: bool) -> Option<String> {
    let has_active = active_index >= 0;
    let is_hidden = !is_listed;
    let has_none = !has_active;
    if is_hidden || has_none {
        return None;
    }
    let option_id = option_id_of(list_id, active_index);
    Some(option_id)
}

/// The title of the topic an article sits in.
pub fn category_title_of(article: &Article) -> &'static str {
    let category = CATEGORIES
        .iter()
        .find(|candidate| candidate.id == article.category);
    let Some(category) = category else {
        return "";
    };
    category.title
}

fn all_results_line_of(count: usize, query: &str) -> String {
    let trimmed = query.trim();
    if count == 1 {
        return format!("See the 1 result for “{trimmed}”");
    }
    format!("See all {count} results for “{trimmed}”")
}

fn index_of(articles: &[&'static Article], article: &Article) -> i32 {
    let position = articles.iter().position(|shown| shown.id == article.id);
    let index = position.unwrap_or_default();
    i32::try_from(index).unwrap_or_default()
}

fn key_class_of(is_pressed: bool) -> String {
    let pressed_look = pressed_quiet_of(is_pressed);
    cn(&[KEY_MOTION, pressed_look])
}

/// Whether `target` sits inside the search.
fn is_inside_of(wrapper: NodeRef<Div>, target: Option<EventTarget>) -> bool {
    let Some(wrapper) = wrapper.get_untracked() else {
        return false;
    };
    let node = target.and_then(|target| target.dyn_into::<Node>().ok());
    let Some(node) = node else {
        return false;
    };
    wrapper.contains(Some(&node))
}

/// Opens the suggestion Enter points at: the highlighted one, else the first.
fn open_active(list_id: &str, active_index: i32) {
    let index = active_index.max(0);
    let option_id = option_id_of(list_id, index);
    let option = document().get_element_by_id(&option_id);
    let link = option.and_then(|option| option.dyn_into::<HtmlElement>().ok());
    if let Some(link) = link {
        link.click();
    }
}

fn marked_part_of(part: MarkedPart) -> AnyView {
    if part.is_match {
        return view! { <mark class="bg-primary/15 text-foreground rounded-[3px]">{part.text}</mark> }
            .into_any();
    }
    view! { <span>{part.text}</span> }.into_any()
}

#[component]
fn MarkedTitle(title: &'static str, words: Memo<Vec<String>>) -> impl IntoView {
    let parts = move || {
        let parts = words.with(|words| marked_parts_of(title, words));
        parts.into_iter().map(marked_part_of).collect_view()
    };
    view! { <span class="min-w-0 truncate">{parts}</span> }
}

/// The highlight behind the active suggestion, travelling to the next one as a `layoutId` does.
#[component]
fn Highlight(travel: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let mark = use_travel(travel, transition);
    view! {
        <span
            node_ref=mark.node()
            class="bg-foreground/[0.06] absolute inset-0 -z-10 rounded-lg"
        ></span>
    }
}

#[component]
fn SuggestionRow(
    article: &'static Article,
    suggestions: Signal<Vec<&'static Article>>,
    active_index: Signal<i32>,
    words: Memo<Vec<String>>,
    list_id: StoredValue<String>,
    travel: TravelGroup,
    travel_transition: Signal<Transition>,
) -> impl IntoView {
    let index = Memo::new(move |_| suggestions.with(|articles| index_of(articles, article)));
    let is_active = Memo::new(move |_| index.get() == active_index.get());
    let option_id = move || list_id.with_value(|list_id| option_id_of(list_id, index.get()));
    let is_selected = move || is_active.get().to_string();
    let keep_focus = |event: ev::MouseEvent| event.prevent_default();
    view! {
        <li role="none">
            <a
                id=option_id
                role="option"
                aria-selected=is_selected
                href=article.href
                tabindex="-1"
                on:mousedown=keep_focus
                class=OPTION
            >
                <Show when=move || is_active.get()>
                    <Highlight travel=travel transition=travel_transition />
                </Show>
                <span class="flex items-center gap-2 text-[13px] font-medium">
                    <MarkedTitle title=article.title words=words />
                </span>
                <span class="text-muted-foreground text-xs">{category_title_of(article)}</span>
            </a>
        </li>
    }
}

/// The search of the help center: suggestions as you type, the typed words marked, the arrows
/// walking them, Enter opening one and a link to every result.
#[component]
pub fn HelpSearch(
    #[prop(into)] query: Signal<String>,
    #[prop(into)] is_open: Signal<bool>,
    #[prop(into)] active_index: Signal<i32>,
    #[prop(into)] suggestions: Signal<Vec<&'static Article>>,
    /// All the articles that match, of which the first few are suggested.
    #[prop(into)]
    match_count: Signal<usize>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    /// While the demonstration plays, the suggestions show without the focus and a click
    /// elsewhere leaves them be.
    #[prop(into)]
    is_demonstrating: Signal<bool>,
    #[prop(into)] on_type: Callback<String>,
    #[prop(into)] on_focus: Callback<()>,
    #[prop(into)] on_move: Callback<i32>,
    #[prop(into)] on_escape: Callback<()>,
    #[prop(into)] on_close: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let wrapper = NodeRef::<Div>::new();
    let input_id = use_id();
    let label_for = input_id.clone();
    let list_id = StoredValue::new(use_id());
    let controls = list_id.get_value();
    let words = Memo::new(move |_| query.with(|query| words_of(query)));
    let is_shown = Memo::new(move |_| {
        let has_words = words.with(|words| !words.is_empty());
        is_open.get() && has_words
    });
    let has_suggestions = Memo::new(move |_| suggestions.with(|articles| !articles.is_empty()));
    let is_listed = Memo::new(move |_| is_shown.get() && has_suggestions.get());
    let active_id = move || {
        list_id.with_value(|list_id| active_id_of(list_id, active_index.get(), is_listed.get()))
    };
    let is_expanded = move || is_listed.get().to_string();
    let listens_outside = Memo::new(move |_| is_shown.get() && !is_demonstrating.get());
    let list_motion = Signal::derive(move || list_motion_of(should_reduce_motion.get()));
    let presence = use_presence(is_shown, list_motion);
    let travel = use_travel_group();
    let travel_transition = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let all_results_line = move || {
        let count = match_count.get();
        query.with(|query| all_results_line_of(count, query))
    };
    // Kept apart, so the list's children stay `Fn`.
    let all_results_look = cn(&[ALL_RESULTS, FOCUS_RING]);
    let all_results_class = StoredValue::new(all_results_look);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        if !listens_outside.get() {
            return;
        }
        let outside = window_event_listener(ev::pointerdown, move |event| {
            let is_inside = is_inside_of(wrapper, event.target());
            if !is_inside {
                on_close.run(());
            }
        });
        on_cleanup(move || outside.remove());
    });
    let handle_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "ArrowDown" {
            event.prevent_default();
            on_move.run(1);
            return;
        }
        if key == "ArrowUp" {
            event.prevent_default();
            on_move.run(-1);
            return;
        }
        if key == "Escape" {
            event.prevent_default();
            on_escape.run(());
            return;
        }
        let is_enter = key == "Enter";
        let opens = is_enter && is_listed.get_untracked();
        if opens {
            event.prevent_default();
            let index = active_index.get_untracked();
            list_id.with_value(|list_id| open_active(list_id, index));
        }
    };
    // The focus may move to the link to every result, which keeps the suggestions open.
    let close_when_leaving = move |event: ev::FocusEvent| {
        let stays_inside = is_inside_of(wrapper, event.related_target());
        if !stays_inside {
            on_close.run(());
        }
    };
    let up_class = Signal::derive(move || key_class_of(pressed.get() == Some("key-up")));
    let down_class = Signal::derive(move || key_class_of(pressed.get() == Some("key-down")));
    let escape_class = Signal::derive(move || key_class_of(pressed.get() == Some("key-escape")));
    view! {
        <div
            node_ref=wrapper
            on:focusout=close_when_leaving
            class="relative w-full max-w-xl text-start"
        >
            <label for=label_for class="sr-only">
                "Search the help center"
            </label>
            <SearchIcon class="text-muted-foreground pointer-events-none absolute start-4 top-1/2 size-[18px] -translate-y-1/2" />
            <Input
                id=input_id
                attr:r#type="search"
                attr:role="combobox"
                attr:autocomplete="off"
                attr:spellcheck="false"
                attr:aria-autocomplete="list"
                attr:aria-expanded=is_expanded
                attr:aria-controls=controls
                attr:aria-activedescendant=active_id
                attr:placeholder="Search payroll, people, taxes"
                value=query
                on_value_change=on_type
                on:focus=move |_| on_focus.run(())
                on:keydown=handle_keys
                class="h-12 rounded-xl ps-11 pe-4 md:text-sm"
            />
            <Show when=move || presence.is_mounted()>
                <div class=LIST style=move || presence.style() node_ref=presence.node()>
                    <Show when=move || has_suggestions.get()>
                        <ul
                            id=list_id.get_value()
                            role="listbox"
                            aria-label="Suggested articles"
                            class="flex flex-col"
                        >
                            <For each=move || suggestions.get() key=|article| article.id let:article>
                                <SuggestionRow
                                    article=article
                                    suggestions=suggestions
                                    active_index=active_index
                                    words=words
                                    list_id=list_id
                                    travel=travel
                                    travel_transition=travel_transition
                                />
                            </For>
                        </ul>
                    </Show>
                    <Show when=move || !has_suggestions.get()>
                        <p class="text-muted-foreground px-3 py-3 text-[13px] text-pretty">
                            {NO_MATCH}
                        </p>
                    </Show>
                    <div class="flex flex-wrap items-center gap-x-3 gap-y-2 px-3 pt-2 pb-1.5">
                        <Show when=move || has_suggestions.get()>
                            <a href=SITE.search_href class=all_results_class.get_value()>
                                {all_results_line}
                                <ArrowRightIcon class="size-3.5" />
                            </a>
                        </Show>
                        <p
                            aria-hidden="true"
                            class="text-muted-foreground ms-auto flex items-center gap-1 text-xs"
                        >
                            <Kbd class=up_class>"↑"</Kbd>
                            <Kbd class=down_class>"↓"</Kbd>
                            <Kbd class=escape_class>"Esc"</Kbd>
                        </p>
                    </div>
                </div>
            </Show>
        </div>
    }
}

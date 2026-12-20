use leptos::ev::{KeyboardEvent, MouseEvent};
use leptos::html::Input as InputElement;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;
use ndekoui_leptos::icons::{SearchIcon, XIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::data::{DOCS, NAV, NavItem, NavSection};
use super::matching::{MarkedPart, items_matching, marked_parts_of, words_of};

/// A mark keeps the browser's yellow unless its background is set.
const MARK: &str = "bg-primary/15 text-foreground rounded-[3px]";

const LINK: &str = "text-muted-foreground hover:bg-foreground/[0.04] hover:text-foreground block rounded-md px-2 py-1.5 text-[13px] transition-colors duration-100";

const CURRENT_LINK: &str = "bg-foreground/[0.06] text-foreground";

const CLEAR: &str = "text-muted-foreground absolute end-1 top-1/2 size-6 -translate-y-1/2";

const EVERY_PAGE: &str =
    "text-primary-ink rounded-sm text-xs font-medium underline-offset-4 hover:underline";

fn current_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("page");
    }
    None
}

fn current_look_of(is_current: bool) -> &'static str {
    if is_current {
        return CURRENT_LINK;
    }
    ""
}

fn part_of(part: MarkedPart) -> AnyView {
    if part.is_match {
        return view! { <mark class=MARK>{part.text}</mark> }.into_any();
    }
    view! { <span>{part.text}</span> }.into_any()
}

/// The title with each searched word marked.
#[component]
fn Marked(text: &'static str, words: Memo<Vec<String>>) -> impl IntoView {
    move || {
        let parts = words.with(|words| marked_parts_of(text, words));
        let views = parts.into_iter().map(part_of);
        views.collect_view()
    }
}

fn has_match(section: &NavSection, words: &[String]) -> bool {
    let items = items_matching(section.items, words);
    !items.is_empty()
}

fn shown_sections_of(words: &[String]) -> Vec<&'static NavSection> {
    let shown = NAV.iter().filter(|section| has_match(section, words));
    shown.collect()
}

/// Whether the keyboard, rather than a pointer, pressed the control of `event`.
fn is_from_keyboard(event: &MouseEvent) -> bool {
    let Some(target) = event.current_target() else {
        return false;
    };
    let Ok(element) = target.dyn_into::<Element>() else {
        return false;
    };
    element.matches(":focus-visible").unwrap_or(false)
}

fn focus_field(input_ref: NodeRef<InputElement>) {
    let Some(input) = input_ref.get_untracked() else {
        return;
    };
    let _ = input.focus();
}

fn link_of(
    item: &'static NavItem,
    words: Memo<Vec<String>>,
    on_pick: Option<Callback<()>>,
) -> impl IntoView {
    let is_current = item.id == DOCS.current_id;
    let current_look = current_look_of(is_current);
    let class = cn(&[LINK, current_look, FOCUS_RING]);
    let pick = move |_: MouseEvent| {
        if let Some(on_pick) = on_pick {
            on_pick.run(());
        }
    };
    view! {
        <li>
            <a href=item.href aria-current=current_of(is_current) on:click=pick class=class>
                <Marked text=item.title words=words />
            </a>
        </li>
    }
}

fn group_of(
    section: &'static NavSection,
    title_id: String,
    words: Memo<Vec<String>>,
    on_pick: Option<Callback<()>>,
) -> impl IntoView {
    let items = Memo::new(move |_| words.with(|words| items_matching(section.items, words)));
    let count = Signal::derive(move || items.with(Vec::len) as f64);
    view! {
        <section aria-labelledby=title_id.clone() class="flex flex-col gap-1">
            <h3 class="text-muted-foreground flex items-center justify-between gap-2 px-2 text-xs font-medium">
                <span id=title_id.clone()>{section.title}</span>
                <MotionNumber value=count class="tabular-nums" />
            </h3>
            <ul class="flex flex-col">
                <For each=move || items.get() key=|item| item.id let:item>
                    {link_of(item, words, on_pick)}
                </For>
            </ul>
        </section>
    }
}

/// The pages of the docs by section, with a search that keeps the pages whose title holds every
/// typed word.
#[component]
pub fn DocsNav(
    #[prop(into)] query: Signal<String>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_search: Callback<String>,
    /// Called when a page is picked, so a sheet that holds the list can close.
    #[prop(optional)]
    on_pick: Option<Callback<()>>,
) -> impl IntoView {
    let input_ref = NodeRef::<InputElement>::new();
    let search_id = use_id();
    let base_id = use_id();
    let words = Memo::new(move |_| query.with(|query| words_of(query)));
    let shown = Memo::new(move |_| words.with(|words| shown_sections_of(words)));
    let has_query = Signal::derive(move || query.with(|query| !query.is_empty()));
    let is_empty = Signal::derive(move || {
        let is_searching = words.with(|words| !words.is_empty());
        let has_none = shown.with(Vec::is_empty);
        is_searching && has_none
    });
    let empty_line = move || {
        let typed = query.with(|query| query.trim().to_string());
        format!("No page title holds “{typed}”.")
    };
    let clear_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("nav-clear");
        let pressed_look = pressed_quiet_of(is_pressed);
        cn(&[CLEAR, pressed_look])
    });
    let every_page_class = cn(&[EVERY_PAGE, FOCUS_RING]);
    let clear_on_escape = move |event: KeyboardEvent| {
        let is_escape = event.key() == "Escape";
        let clears = is_escape && has_query.get_untracked();
        if !clears {
            return;
        }
        event.prevent_default();
        event.stop_propagation();
        on_search.run(String::new());
    };
    // The clear control leaves with the search it cleared, so its field takes the focus back.
    let clear_search = move |_: MouseEvent| {
        on_search.run(String::new());
        focus_field(input_ref);
    };
    // The empty state leaves with the search too: a keyboard goes back to the field.
    let show_every_page = move |event: MouseEvent| {
        let is_keyboard = is_from_keyboard(&event);
        on_search.run(String::new());
        if is_keyboard {
            focus_field(input_ref);
        }
    };
    let group = move |section: &'static NavSection| {
        let title_id = format!("{base_id}-{}", section.id);
        group_of(section, title_id, words, on_pick)
    };
    view! {
        <nav aria-label="Documentation" class="flex flex-col gap-5">
            <div class="relative">
                <label for=search_id.clone() class="sr-only">
                    "Search the docs"
                </label>
                <SearchIcon class="text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" />
                <Input
                    node_ref=input_ref
                    id=search_id
                    attr:r#type="search"
                    attr:autocomplete="off"
                    attr:spellcheck="false"
                    attr:placeholder="Search the docs"
                    value=query
                    on_value_change=on_search
                    on:keydown=clear_on_escape
                    class="ps-8 pe-8"
                />
                <Show when=move || has_query.get()>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label="Clear the search"
                        on_click=clear_search
                        class=clear_class
                    >
                        <XIcon class="size-3.5" />
                    </Button>
                </Show>
            </div>
            <For each=move || shown.get() key=|section| section.id children=group />
            <Show when=move || is_empty.get()>
                <div class="flex flex-col items-start gap-2 px-2">
                    <p class="text-muted-foreground text-[13px] text-pretty">{empty_line}</p>
                    <button
                        type="button"
                        on:click=show_every_page
                        class=every_page_class.clone()
                    >
                        "Show every page"
                    </button>
                </div>
            </Show>
        </nav>
    }
}

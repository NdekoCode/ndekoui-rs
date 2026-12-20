//! The search palette, as `app/_site/site-search/search-palette.tsx` draws
//! it: a field, a tab per kind of result, the list, and the keys that move
//! through it.

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::command::{CommandInput, CommandRoot};
use ndekoui_leptos::icons::{IconProps, SearchIcon};
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, KeyboardEvent, ScrollIntoViewOptions, ScrollLogicalPosition};

use super::recent_searches::{read_recent_searches, store_recent_searches};
use super::search_copy::{
    COMMAND_CLASS, DESCRIPTION, INPUT_CLASS, LIST_CLASS, PALETTE_CLASS, PALETTE_NAME, PaletteView,
    TAB_SCROLLER_CLASS, recent_with, status_text_of, view_of,
};
use super::search_keys::{KeyPress, tab_from_key};
use super::search_kinds::{SEARCH_TABS, SearchTab};
use super::search_results::{BrowseView, EmptyView, ResultsView, StartView, tab_icon_of};
use super::search_score::{has_search_terms, rank_records};
use super::search_sections::{sections_for_tab, tab_count_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::command::CommandList;
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogTitle, InitialFocusTarget,
};
use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::ui::tabs::{Tabs, TabsList, TabsTab};

const ACTIVE_TAB: &str = "[data-active]";

fn key_press_of(event: &KeyboardEvent) -> KeyPress {
    KeyPress {
        key: event.key(),
        code: event.code(),
        shift: event.shift_key(),
        alt: event.alt_key(),
        ctrl: event.ctrl_key(),
        meta: event.meta_key(),
    }
}

/// Moves the focus to the field of the row at `row`.
fn focus_field(row: NodeRef<Div>) {
    let Some(row) = row.get_untracked() else {
        return;
    };
    let field = row.query_selector("input").ok().flatten();
    let field = field.and_then(|field| field.dyn_into::<HtmlElement>().ok());
    if let Some(field) = field {
        let _ = field.focus();
    }
}

fn show_active_tab(scroller: &HtmlElement) {
    let active_tab = scroller.query_selector(ACTIVE_TAB).ok().flatten();
    let Some(active_tab) = active_tab else {
        return;
    };
    let options = ScrollIntoViewOptions::new();
    options.set_block(ScrollLogicalPosition::Nearest);
    options.set_inline(ScrollLogicalPosition::Nearest);
    active_tab.scroll_into_view_with_scroll_into_view_options(&options);
}

#[component]
fn SearchInputRow(row: NodeRef<Div>, query: RwSignal<String>) -> impl IntoView {
    let button = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
    let cancel_class = cn(&[&button, "sm:hidden"]);
    let change_query = Callback::new(move |typed| query.set(typed));
    view! {
        <div
            node_ref=row
            class="hairline-b border-border flex h-12 shrink-0 items-center gap-2.5 ps-4 pe-2 sm:pe-4"
        >
            <SearchIcon class="text-muted-foreground size-4 shrink-0" />
            <CommandInput
                value=query
                on_value_change=change_query
                placeholder=PALETTE_NAME
                class=INPUT_CLASS
            />
            <DialogClose class=cancel_class>"Cancel"</DialogClose>
        </div>
    }
}

#[component]
fn SearchTabs(
    #[prop(into)] tab: Signal<SearchTab>,
    count_of: Callback<SearchTab, usize>,
    on_show_tab: Callback<SearchTab>,
) -> impl IntoView {
    let scroller = NodeRef::<Div>::new();
    Effect::new(move |_| {
        tab.track();
        if let Some(scroller) = scroller.get() {
            show_active_tab(&scroller);
        }
    });
    let value = Signal::derive(move || tab.get().as_str().to_string());
    let choose_value = Callback::new(move |value: String| {
        if let Some(next_tab) = SearchTab::from_value(&value) {
            on_show_tab.run(next_tab);
        }
    });
    let tab_button_of = move |tab: SearchTab| {
        let draw_icon = tab_icon_of(tab);
        let icon = draw_icon(IconProps::builder().build());
        // A click on a tab keeps the caret in the field, so typing carries on.
        view! {
            <TabsTab value=tab.as_str() on:mousedown=move |event| event.prevent_default()>
                {icon}
                {tab.label()}
                <span class="text-muted-foreground min-w-[3ch] text-[11px] font-normal tabular-nums">
                    {move || count_of.run(tab)}
                </span>
            </TabsTab>
        }
    };
    view! {
        <Tabs value on_value_change=choose_value class="shrink-0 gap-0">
            <div node_ref=scroller class=TAB_SCROLLER_CLASS>
                <TabsList
                    attr:aria-label="Kinds of results"
                    class="w-max min-w-full gap-3 px-4"
                >
                    {SEARCH_TABS.into_iter().map(tab_button_of).collect_view()}
                </TabsList>
            </div>
        </Tabs>
    }
}

#[component]
fn KeyHint(
    keys: &'static [&'static str],
    label: &'static str,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let hint_class = cn(&["flex items-center gap-1.5", class]);
    let caps = move || {
        let caps = keys.iter().map(|key| view! { <Kbd>{*key}</Kbd> });
        caps.collect_view()
    };
    view! {
        <span class=hint_class>
            <KbdGroup>{caps()}</KbdGroup>
            {label}
        </span>
    }
}

#[component]
fn KeyboardHints() -> impl IntoView {
    view! {
        <div
            aria-hidden="true"
            class="bg-foreground/[0.025] text-muted-foreground hidden shrink-0 items-center gap-4 px-4 py-2 text-xs sm:flex"
        >
            <KeyHint keys=&["↑", "↓"] label="Move" />
            <KeyHint keys=&["Enter"] label="Open" />
            <KeyHint keys=&["Tab"] label="Switch kind" />
            <KeyHint keys=&["Esc"] label="Close" class="ms-auto" />
        </div>
    }
}

/// In the page only while the palette is open, so the query and the tab
/// start fresh each time.
#[component]
fn PaletteBody(is_open: RwSignal<bool>) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let tab = RwSignal::new(SearchTab::All);
    let recent_searches = StoredValue::new(read_recent_searches());
    let field_row = NodeRef::<Div>::new();

    let has_query = Memo::new(move |_| query.with(|query| has_search_terms(query)));
    let ranked = Memo::new(move |_| query.with(|query| rank_records(query)));
    let count_of = Callback::new(move |tab: SearchTab| {
        let has_query = has_query.get();
        ranked.with(|ranked| tab_count_of(tab, ranked, has_query))
    });
    let visible_count = move || count_of.run(tab.get());
    let palette_view = Memo::new(move |_| view_of(has_query.get(), tab.get(), visible_count()));
    let status_text = move || status_text_of(palette_view.get(), visible_count());

    let show_tab = Callback::new(move |next_tab: SearchTab| {
        tab.set(next_tab);
        focus_field(field_row);
    });
    let search_for = move |text: String| {
        query.set(text);
        focus_field(field_row);
    };
    let pick_recent = Callback::new(search_for);
    let clear = Callback::new(move |()| search_for(String::new()));
    let open_href = Callback::new(move |href: String| {
        let query = query.get_untracked();
        let kept = recent_searches.with_value(|recent| recent_with(&query, recent));
        store_recent_searches(&kept);
        is_open.set(false);
        let _ = window().location().set_href(&href);
    });

    let follow_keys = move |event: KeyboardEvent| {
        if event.is_composing() {
            return;
        }
        let press = key_press_of(&event);
        let Some(next_tab) = tab_from_key(&press, tab.get_untracked()) else {
            return;
        };
        event.prevent_default();
        show_tab.run(next_tab);
    };

    let content = move || match palette_view.get() {
        PaletteView::Start => view! {
            <StartView
                recent_searches=recent_searches.get_value()
                on_pick_recent=pick_recent
                on_open=open_href
            />
        }
        .into_any(),
        PaletteView::Browse(kind) => view! { <BrowseView kind on_open=open_href /> }.into_any(),
        PaletteView::Results => {
            let tab = tab.get();
            let sections = ranked.with(|ranked| sections_for_tab(ranked, tab));
            view! { <ResultsView sections tab on_open=open_href on_show_tab=show_tab /> }.into_any()
        }
        PaletteView::Empty => view! {
            <EmptyView
                query=query.get()
                tab=tab.get()
                total_matches=count_of.run(SearchTab::All)
                on_show_tab=show_tab
                on_clear=clear
            />
        }
        .into_any(),
    };

    view! {
        <CommandRoot
            label=PALETTE_NAME
            should_filter=false
            loops=true
            vim_bindings=false
            class=COMMAND_CLASS
            attr:data-slot="command"
            on:keydown=follow_keys
        >
            <SearchInputRow row=field_row query />
            <SearchTabs tab count_of on_show_tab=show_tab />
            <AnimatedSize class="shrink-0">
                <CommandList class=LIST_CLASS>{content}</CommandList>
            </AnimatedSize>
            <p aria-live="polite" class="sr-only">
                {status_text}
            </p>
            <KeyboardHints />
        </CommandRoot>
    }
}

/// Opens instantly: it is reached from the keyboard many times a day, so it
/// carries no entrance motion.
#[component]
pub fn SearchPalette(is_open: RwSignal<bool>) -> impl IntoView {
    let change_open = Callback::new(move |next_open| is_open.set(next_open));
    // The field is the palette's first tabbable element.
    let initial_focus = Callback::new(|_| InitialFocusTarget::FirstTabbable);
    view! {
        <Dialog open=is_open on_open_change=change_open>
            <DialogContent
                instant=true
                animate_size=false
                show_close_button=false
                initial_focus=initial_focus
                content_class="min-h-0 gap-0"
                class=PALETTE_CLASS
            >
                <DialogTitle class="sr-only">{PALETTE_NAME}</DialogTitle>
                <DialogDescription class="sr-only">{DESCRIPTION}</DialogDescription>
                <PaletteBody is_open />
            </DialogContent>
        </Dialog>
    }
}

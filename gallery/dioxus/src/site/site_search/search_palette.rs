//! The search palette, as `app/_site/site-search/search-palette.tsx` draws
//! it: a field, a tab per kind of result, the list, and the keys that move
//! through it.

use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::command::{CommandInput, CommandRoot};
use ndekoui_dioxus::icons::SearchIcon;

use super::search_copy::{
    COMMAND_CLASS, DESCRIPTION, INPUT_CLASS, LIST_CLASS, PALETTE_CLASS, PALETTE_NAME, PaletteView,
    TAB_SCROLLER_CLASS, status_text_of, view_of,
};
use super::search_keys::{KeyPress, tab_from_key};
use super::search_kinds::{SEARCH_TABS, SearchTab};
use super::search_results::{BrowseView, EmptyView, ResultsView, StartView, tab_icon};
use super::search_score::{RankedRecord, has_search_terms, rank_records};
use super::search_sections::{sections_for_tab, tab_count_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::command::CommandList;
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogTitle, InitialFocusTarget,
    InteractionType,
};
use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::ui::tabs::{Tabs, TabsList, TabsTab};

/// Brings the chosen tab of the palette into view.
const SHOW_ACTIVE_TAB: &str = r#"
const list = document.querySelector('[aria-label="Kinds of results"]');
const activeTab = list?.querySelector("[data-active]");
activeTab?.scrollIntoView({ block: "nearest", inline: "nearest" });
"#;

type Field = Signal<Option<Rc<MountedData>>>;

fn key_press_of(event: &KeyboardEvent) -> KeyPress {
    let modifiers = event.modifiers();
    KeyPress {
        key: event.key().to_string(),
        code: event.code().to_string(),
        shift: modifiers.shift(),
        alt: modifiers.alt(),
        ctrl: modifiers.ctrl(),
        meta: modifiers.meta(),
    }
}

async fn focus_field(field: Field) {
    let held = field.peek().clone();
    let Some(held) = held else {
        return;
    };
    let _ = held.set_focus(true).await;
}

#[component]
fn SearchInputRow(field: Field, query: Signal<String>) -> Element {
    let button = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
    let cancel_class = cn(&[&button, "sm:hidden"]);
    let keep_field = dioxus_elements::events::onmounted(move |event: MountedEvent| {
        field.set(Some(event.data()));
    });
    rsx! {
        div { class: "hairline-b border-border flex h-12 shrink-0 items-center gap-2.5 ps-4 pe-2 sm:pe-4",
            SearchIcon { class: "text-muted-foreground size-4 shrink-0" }
            CommandInput {
                attributes: vec![keep_field],
                value: query(),
                on_value_change: move |typed| query.set(typed),
                placeholder: PALETTE_NAME,
                class: INPUT_CLASS,
            }
            DialogClose { class: cancel_class, "Cancel" }
        }
    }
}

#[component]
fn SearchTabButton(tab: SearchTab, count: usize) -> Element {
    // A click on a tab keeps the caret in the field, so typing carries on.
    let keep_field_focus =
        dioxus_elements::events::onmousedown(|event: MouseEvent| event.prevent_default());
    rsx! {
        TabsTab { attributes: vec![keep_field_focus], value: tab.as_str(),
            {tab_icon(tab)}
            {tab.label()}
            span { class: "text-muted-foreground min-w-[3ch] text-[11px] font-normal tabular-nums",
                "{count}"
            }
        }
    }
}

#[component]
fn SearchTabs(
    tab: Signal<SearchTab>,
    ranked: Memo<Vec<RankedRecord>>,
    has_query: bool,
    on_show_tab: EventHandler<SearchTab>,
) -> Element {
    use_effect(move || {
        tab.read();
        document::eval(SHOW_ACTIVE_TAB);
    });
    let choose_value = move |value: String| {
        if let Some(next_tab) = SearchTab::from_value(&value) {
            on_show_tab.call(next_tab);
        }
    };
    rsx! {
        Tabs {
            value: tab().as_str(),
            on_value_change: choose_value,
            class: "shrink-0 gap-0",
            div { class: TAB_SCROLLER_CLASS,
                TabsList {
                    aria_label: "Kinds of results",
                    class: "w-max min-w-full gap-3 px-4",
                    for value in SEARCH_TABS {
                        SearchTabButton {
                            key: "{value.as_str()}",
                            tab: value,
                            count: tab_count_of(value, &ranked.read(), has_query),
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn KeyHint(
    keys: &'static [&'static str],
    label: &'static str,
    #[props(default)] class: &'static str,
) -> Element {
    let hint_class = cn(&["flex items-center gap-1.5", class]);
    rsx! {
        span { class: hint_class,
            KbdGroup {
                for cap in keys {
                    Kbd { key: "{cap}", "{cap}" }
                }
            }
            {label}
        }
    }
}

#[component]
fn KeyboardHints() -> Element {
    rsx! {
        div {
            "aria-hidden": "true",
            class: "bg-foreground/[0.025] text-muted-foreground hidden shrink-0 items-center gap-4 px-4 py-2 text-xs sm:flex",
            KeyHint { keys: &["↑", "↓"], label: "Move" }
            KeyHint { keys: &["Enter"], label: "Open" }
            KeyHint { keys: &["Tab"], label: "Switch kind" }
            KeyHint { keys: &["Esc"], label: "Close", class: "ms-auto" }
        }
    }
}

/// In the page only while the palette is open, so the query and the tab
/// start fresh each time.
#[component]
fn PaletteBody(
    recent_searches: Signal<Vec<String>>,
    on_open_href: EventHandler<(String, String)>,
) -> Element {
    let mut query = use_signal(String::new);
    let mut tab = use_signal(|| SearchTab::All);
    let field: Field = use_signal(|| None);

    let ranked = use_memo(move || rank_records(&query.read()));
    let has_query = has_search_terms(&query.read());
    let current_tab = tab();
    let total_matches = ranked.read().len();
    let visible_count = tab_count_of(current_tab, &ranked.read(), has_query);
    let palette_view = view_of(has_query, current_tab, visible_count);
    let status_text = status_text_of(palette_view, visible_count);

    let show_tab = use_callback(move |next_tab: SearchTab| {
        tab.set(next_tab);
        spawn(focus_field(field));
    });
    let search_for = use_callback(move |text: String| {
        query.set(text);
        spawn(focus_field(field));
    });
    let open_href = use_callback(move |href: String| {
        let query = query.peek().clone();
        on_open_href.call((query, href));
    });

    let follow_keys = dioxus_elements::events::onkeydown(move |event: KeyboardEvent| {
        if event.is_composing() {
            return;
        }
        let press = key_press_of(&event);
        let Some(next_tab) = tab_from_key(&press, *tab.peek()) else {
            return;
        };
        event.prevent_default();
        show_tab.call(next_tab);
    });

    let content = match palette_view {
        PaletteView::Start => rsx! {
            StartView {
                recent_searches: recent_searches(),
                on_pick_recent: search_for,
                on_open: open_href,
            }
        },
        PaletteView::Browse(kind) => rsx! {
            BrowseView { kind, on_open: open_href }
        },
        PaletteView::Results => rsx! {
            ResultsView {
                query: query(),
                sections: sections_for_tab(&ranked.read(), current_tab),
                tab: current_tab,
                on_open: open_href,
                on_show_tab: show_tab,
            }
        },
        PaletteView::Empty => rsx! {
            EmptyView {
                query: query(),
                tab: current_tab,
                total_matches,
                on_show_tab: show_tab,
                on_clear: move |()| search_for.call(String::new()),
            }
        },
    };

    rsx! {
        CommandRoot {
            attributes: vec![follow_keys],
            label: PALETTE_NAME,
            should_filter: false,
            loops: true,
            vim_bindings: false,
            class: COMMAND_CLASS,
            "data-slot": "command",
            SearchInputRow { field, query }
            SearchTabs { tab, ranked, has_query, on_show_tab: show_tab }
            AnimatedSize { class: "shrink-0",
                CommandList { class: LIST_CLASS, {content} }
            }
            p { "aria-live": "polite", class: "sr-only", {status_text} }
            KeyboardHints {}
        }
    }
}

/// Opens instantly: it is reached from the keyboard many times a day, so it
/// carries no entrance motion.
#[component]
pub fn SearchPalette(
    open: bool,
    on_open_change: EventHandler<bool>,
    recent_searches: Signal<Vec<String>>,
    /// Runs with the query and the address of the chosen page.
    on_open_href: EventHandler<(String, String)>,
) -> Element {
    // The field is the palette's first tabbable element.
    let initial_focus =
        use_callback(|_: Option<InteractionType>| InitialFocusTarget::FirstTabbable);
    rsx! {
        Dialog { open, on_open_change,
            DialogContent {
                instant: true,
                animate_size: false,
                show_close_button: false,
                initial_focus,
                content_class: "min-h-0 gap-0",
                class: PALETTE_CLASS,
                DialogTitle { class: "sr-only", {PALETTE_NAME} }
                DialogDescription { class: "sr-only", {DESCRIPTION} }
                PaletteBody { recent_searches, on_open_href }
            }
        }
    }
}

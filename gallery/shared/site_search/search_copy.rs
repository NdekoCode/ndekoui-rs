//! The words of the search palette and what it shows, as
//! `app/_site/site-search/search-palette.tsx` and `search-results.tsx` write
//! them. The index is part of the gallery's code, so the palette never waits
//! for it and has neither of ndekoui's loading and error views.

use super::search_kinds::{SearchKind, SearchTab};
use super::search_sections::ResultSection;
use crate::kit::page::count_label_of;

pub const PALETTE_NAME: &str = "Search ndekoui";

pub const DESCRIPTION: &str = "Type to search. The arrow keys move through the results and Enter opens one. Tab and Shift+Tab switch between kinds, and Ctrl with a number from 1 to 6 jumps to one.";

pub const SEARCH_LABEL: &str = "Search the library";

pub const KEY_SHORTCUTS: &str = "Meta+K Control+K /";

/// ndekoui's `Command` with the palette's own classes. The registry's
/// `Command` takes neither `should_filter`, `loops` nor `vim_bindings`, so
/// the palette draws the part under it.
pub const COMMAND_CLASS: &str = "text-popover-foreground flex size-full flex-col overflow-hidden min-h-0 rounded-none bg-transparent";

/// Anchored near the top, so a list that grows or shrinks never moves the
/// field people type in.
pub const PALETTE_CLASS: &str = "top-3 max-h-[calc(100dvh-1.5rem)] max-w-[44rem] translate-y-0 overflow-hidden p-0 sm:top-[12dvh] sm:max-h-[76dvh]";

pub const LIST_CLASS: &str =
    "max-h-[min(26rem,calc(100dvh-12rem))] p-1.5 sm:max-h-[min(26rem,calc(76dvh-8rem))]";

pub const INPUT_CLASS: &str = "placeholder:text-muted-foreground/75 h-full min-w-0 flex-1 bg-transparent text-base outline-none md:text-sm";

pub const TAB_SCROLLER_CLASS: &str =
    "overflow-x-auto [scrollbar-width:none] [&::-webkit-scrollbar]:hidden";

pub const FIELD_CLASS: &str = "text-muted-foreground hover:text-foreground me-1 hidden h-8 cursor-pointer items-center gap-2 ps-2.5 pe-1.5 text-left lg:flex lg:w-44 xl:w-56";

pub const ROW_CLASS: &str = "h-auto min-h-11 gap-3 py-1.5";

pub const QUIET_ROW_CLASS: &str = "h-auto min-h-9 gap-3 py-1 text-muted-foreground";

pub const TILE_CLASS: &str = "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md";

/// What the palette shows under its tabs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PaletteView {
    Start,
    Browse(SearchKind),
    Results,
    Empty,
}

pub fn view_of(has_query: bool, tab: SearchTab, visible_count: usize) -> PaletteView {
    if !has_query {
        return match tab {
            SearchTab::All => PaletteView::Start,
            SearchTab::Kind(kind) => PaletteView::Browse(kind),
        };
    }
    if visible_count == 0 {
        return PaletteView::Empty;
    }
    PaletteView::Results
}

/// What screen readers hear as the results change.
pub fn status_text_of(view: PaletteView, count: usize) -> String {
    match view {
        PaletteView::Results => count_label_of(count, "result", "results"),
        PaletteView::Empty => "No results".to_string(),
        PaletteView::Start | PaletteView::Browse(_) => String::new(),
    }
}

/// A page the palette offers before anything is typed.
#[derive(PartialEq)]
pub struct StartingPoint {
    pub title: &'static str,
    pub description: &'static str,
    pub href: &'static str,
    /// The kind whose icon it shows; the installation page has its own.
    pub kind: Option<SearchKind>,
}

pub const STARTING_POINTS: &[StartingPoint] = &[
    StartingPoint {
        title: "Installation",
        description: "Set up cargo ndekoui and the theme, then add any item",
        href: "/docs/installation",
        kind: None,
    },
    StartingPoint {
        title: "Primitives",
        description: "Every primitive on one page, in light and dark",
        href: "/kit",
        kind: Some(SearchKind::Primitive),
    },
    StartingPoint {
        title: "Components",
        description: "Ready-made components grouped by family",
        href: "/components",
        kind: Some(SearchKind::Component),
    },
    StartingPoint {
        title: "Blocks",
        description: "Whole sections of a product, built with fictional data",
        href: "/blocks",
        kind: Some(SearchKind::Block),
    },
    StartingPoint {
        title: "Templates",
        description: "Complete pages assembled from the blocks",
        href: "/templates",
        kind: Some(SearchKind::Template),
    },
    StartingPoint {
        title: "Motion",
        description: "Animated components and how to use them",
        href: "/docs",
        kind: Some(SearchKind::Motion),
    },
];

pub fn kind_count_of(kind: SearchKind, count: usize) -> String {
    count_label_of(count, kind.singular(), kind.plural())
}

pub fn more_note_of(section: &ResultSection) -> String {
    let shown = section.items.len();
    let total = kind_count_of(section.kind, section.total);
    format!("The {shown} best of {total}. Add a word to narrow them")
}

/// What the palette says when nothing in the tab matches.
#[derive(Clone, PartialEq)]
pub struct EmptyMessage {
    pub title: String,
    pub hint: &'static str,
    /// The row that leads to the other kinds' results, when they have some;
    /// else a row clears the search.
    pub show_all_label: Option<String>,
}

pub fn empty_message_of(query: &str, tab: SearchTab, total_matches: usize) -> EmptyMessage {
    let trimmed = query.trim();
    let quoted = format!("“{trimmed}”");
    let is_kind_tab = tab != SearchTab::All;
    let has_matches_elsewhere = total_matches > 0;
    let can_show_all = is_kind_tab && has_matches_elsewhere;
    if can_show_all {
        let results = count_label_of(total_matches, "result", "results");
        return EmptyMessage {
            title: format!("Nothing in {} matches {quoted}", tab.label()),
            hint: "The other kinds have results for it",
            show_all_label: Some(format!("Show the {results} in All")),
        };
    }
    EmptyMessage {
        title: format!("No results for {quoted}"),
        hint: "Check the spelling, or search for a category such as dialog or pricing",
        show_all_label: None,
    }
}

/// The key the browser keeps the recent searches under, as ndekoui does.
pub const RECENT_SEARCHES_KEY: &str = "ndeko-ui:recent-searches";

pub const MAX_RECENT_SEARCHES: usize = 5;

/// The recent searches once `query` is one of them, the latest first.
pub fn recent_with(query: &str, recent_searches: &[String]) -> Vec<String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return recent_searches.to_vec();
    }
    let key = trimmed.to_lowercase();
    let mut kept = vec![trimmed.to_string()];
    let others = recent_searches
        .iter()
        .filter(|recent| recent.to_lowercase() != key);
    kept.extend(others.cloned());
    kept.truncate(MAX_RECENT_SEARCHES);
    kept
}

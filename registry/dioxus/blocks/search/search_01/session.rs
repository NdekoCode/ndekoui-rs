use ndekoui_dioxus::time::now_ms;

use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};

use super::data::{IndexedPage, PageType};
use super::search::{TypeFilter, matches_of, of_type};

#[derive(Clone, PartialEq)]
pub struct SearchState {
    pub query: String,
    pub filter: TypeFilter,
    /// The page of results, counted from 1.
    pub page: usize,
    /// The result Enter opens, on the current page. Nothing is highlighted before the arrows are
    /// used.
    pub active_index: i32,
    pub search_ms: f64,
}

#[derive(Clone, PartialEq)]
pub enum SearchAction {
    Typed { value: String },
    TypePicked { filter: TypeFilter },
    Moved { by: i32 },
    Paged { page: usize },
    Cleared,
}

type Step = SessionStep<SearchState, SearchAction>;

const PAGE_SIZE: usize = 5;

const NOTHING_HIGHLIGHTED: i32 = -1;

pub fn initial() -> SearchState {
    SearchState {
        query: String::new(),
        filter: TypeFilter::All,
        page: 1,
        active_index: NOTHING_HIGHLIGHTED,
        search_ms: 0.0,
    }
}

pub fn results_in(state: &SearchState) -> Vec<&'static IndexedPage> {
    let matches = matches_of(&state.query);
    of_type(&matches, state.filter)
}

pub fn page_count_of(result_count: usize) -> usize {
    let pages = result_count.div_ceil(PAGE_SIZE);
    pages.max(1)
}

pub fn page_of_results(state: &SearchState) -> Vec<&'static IndexedPage> {
    let results = results_in(state);
    let start = (state.page - 1) * PAGE_SIZE;
    let shown = results.into_iter().skip(start);
    shown.take(PAGE_SIZE).collect()
}

/// The search itself is timed where it runs, so the figure on the page is the real one.
fn searched(state: &SearchState, query: &str) -> SearchState {
    let started_at = now_ms();
    let _ = matches_of(query);
    let search_ms = now_ms() - started_at;
    SearchState {
        query: query.to_string(),
        page: 1,
        active_index: NOTHING_HIGHLIGHTED,
        search_ms,
        ..state.clone()
    }
}

fn next_index_of(current: i32, by: i32, count: i32) -> i32 {
    if current == NOTHING_HIGHLIGHTED {
        if by == 1 {
            return 0;
        }
        return count - 1;
    }
    let moved = current + by + count;
    moved % count
}

fn moved(state: &SearchState, by: i32) -> SearchState {
    let shown = page_of_results(state);
    let count = i32::try_from(shown.len()).unwrap_or_default();
    if count == 0 {
        return state.clone();
    }
    let active_index = next_index_of(state.active_index, by, count);
    SearchState {
        active_index,
        ..state.clone()
    }
}

fn paged(state: &SearchState, page: usize) -> SearchState {
    let results = results_in(state);
    let page_count = page_count_of(results.len());
    let is_in_range = (1..=page_count).contains(&page);
    if !is_in_range {
        return state.clone();
    }
    SearchState {
        page,
        active_index: NOTHING_HIGHLIGHTED,
        ..state.clone()
    }
}

pub fn reducer(state: &SearchState, action: &SearchAction) -> SearchState {
    match action {
        SearchAction::Typed { value } => searched(state, value),
        SearchAction::TypePicked { filter } => SearchState {
            filter: *filter,
            page: 1,
            active_index: NOTHING_HIGHLIGHTED,
            ..state.clone()
        },
        SearchAction::Moved { by } => moved(state, *by),
        SearchAction::Paged { page } => paged(state, *page),
        SearchAction::Cleared => initial(),
    }
}

const KEY_MS: u64 = 95;

fn typing(text: &str, start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(text);
    prefixes
        .into_iter()
        .enumerate()
        .map(|(index, value)| {
            let after = key_delay_of(index, start_after, KEY_MS);
            SessionStep::new(after as f64, SearchAction::Typed { value }).by(StepBy::Demo)
        })
        .collect()
}

fn arrow(after: f64) -> Step {
    SessionStep::new(after, SearchAction::Moved { by: 1 })
        .by(StepBy::Demo)
        .press("key-down")
}

pub fn filter_press_of(filter: TypeFilter) -> &'static str {
    match filter {
        TypeFilter::All => "type-all",
        TypeFilter::Of(PageType::Guide) => "type-guide",
        TypeFilter::Of(PageType::Api) => "type-api",
        TypeFilter::Of(PageType::Changelog) => "type-changelog",
        TypeFilter::Of(PageType::Community) => "type-community",
    }
}

fn picked(after: f64, filter: TypeFilter) -> Step {
    let press = filter_press_of(filter);
    SessionStep::new(after, SearchAction::TypePicked { filter })
        .by(StepBy::Demo)
        .press(press)
}

fn cleared(after: f64) -> Step {
    SessionStep::new(after, SearchAction::Cleared)
        .by(StepBy::Demo)
        .press("key-escape")
}

/// Someone searches, walks the results, narrows to guides and back, turns a page and clears;
/// then a misspelled word finds nothing and the correction the page offers is taken. The round
/// ends empty.
pub fn script() -> Vec<Step> {
    let correction = SearchAction::Typed {
        value: "signature".to_string(),
    };
    [
        typing("deliver", 1400),
        vec![
            arrow(1300.0),
            arrow(650.0),
            picked(1500.0, TypeFilter::Of(PageType::Guide)),
            picked(1700.0, TypeFilter::All),
            SessionStep::new(1300.0, SearchAction::Paged { page: 2 })
                .by(StepBy::Demo)
                .press("page-2"),
            cleared(1900.0),
        ],
        typing("signatre", 1100),
        vec![
            SessionStep::new(1700.0, correction)
                .by(StepBy::Demo)
                .press("correction"),
            cleared(2300.0),
        ],
    ]
    .concat()
}

/// Under reduced motion the results of a search are on the page with the first one highlighted.
pub fn resting() -> SearchState {
    SearchState {
        query: "deliver".to_string(),
        filter: TypeFilter::All,
        page: 1,
        active_index: 0,
        search_ms: 0.0,
    }
}

pub const LOOP_AFTER_MS: f64 = 2200.0;
